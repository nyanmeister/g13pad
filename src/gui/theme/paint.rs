// SPDX-License-Identifier: GPL-3.0-or-later
//! What the theme draws beyond egui's own widgets: gradients, the hexagon mesh, glow and keycaps. All
//! of it is still, a few hundred triangles a frame.
use super::{mix, Look};
use egui::epaint::{RectShape, Vertex, WHITE_UV};
use egui::{
    pos2, vec2, Color32, ColorImage, CornerRadius, Mesh, Painter, Pos2, Rect, Response, Shape,
    Stroke, TextureOptions, Ui, Vec2,
};

/// The mesh repeats every so many pixels, across and down.
const TILE: [usize; 2] = [36, 21];

/// How light a pixel of the mesh is: hexagon outlines, 12 pixels to a side.
fn honeycomb(x: usize, y: usize) -> u8 {
    const SIDE: f32 = 12.0;
    const HIGH: f32 = TILE[1] as f32;
    let mut nearest = [f32::MAX; 2];
    for column in -1..=3 {
        for row in -1..=2 {
            let shift = if column % 2 == 0 { 0.0 } else { 0.5 };
            let centre = [column as f32 * 1.5 * SIDE, (row as f32 + shift) * HIGH];
            let d = (x as f32 - centre[0]).hypot(y as f32 - centre[1]);
            if d < nearest[0] {
                nearest = [d, nearest[0]];
            } else if d < nearest[1] {
                nearest[1] = d;
            }
        }
    }
    // On the line between two cells a pixel is as far from the one centre as from the other.
    (255.0 * (1.0 - (nearest[1] - nearest[0]) / 1.6).max(0.0)) as u8
}

/// One repeat of the mesh as white of varying opacity, tiled by the graphics card.
pub(super) fn mesh_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let [w, h] = TILE;
    let pixels = (0..w * h)
        .map(|i| Color32::from_white_alpha(honeycomb(i % w, i / w)))
        .collect();
    ctx.load_texture(
        "editor-mesh",
        ColorImage::new([w, h], pixels),
        TextureOptions::NEAREST_REPEAT,
    )
}

fn vertex(pos: Pos2, color: Color32) -> Vertex {
    Vertex {
        pos,
        uv: WHITE_UV,
        color,
    }
}

/// A rectangle shaded from its upper edge to its lower one.
fn vertical(painter: &Painter, rect: Rect, [top, bottom]: [Color32; 2]) {
    let mesh = Mesh {
        vertices: vec![
            vertex(rect.left_top(), top),
            vertex(rect.right_top(), top),
            vertex(rect.right_bottom(), bottom),
            vertex(rect.left_bottom(), bottom),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        ..Default::default()
    };
    painter.add(mesh);
}

/// A horizontal hairline that is `colour` in the middle and fades out at both ends.
fn hairline(painter: &Painter, rect: Rect, colour: Color32) {
    let mut mesh = Mesh::default();
    for (x, c) in [
        (rect.left(), colour.gamma_multiply(0.15)),
        (rect.left() + rect.width() * 0.25, colour),
        (rect.right(), colour.gamma_multiply(0.05)),
    ] {
        let i = mesh.vertices.len() as u32;
        mesh.vertices.push(vertex(pos2(x, rect.top()), c));
        mesh.vertices.push(vertex(pos2(x, rect.bottom()), c));
        if i > 0 {
            mesh.indices.extend([i - 2, i - 1, i, i - 1, i, i + 1]);
        }
    }
    painter.add(mesh);
}

/// Light falling off from a centre to nothing at `radii`.
fn radial(painter: &Painter, centre: Pos2, radii: Vec2, colour: Color32) {
    const SPOKES: u32 = 40;
    const RINGS: u32 = 6;
    let mut mesh = Mesh::default();
    mesh.vertices.push(vertex(centre, colour));
    for ring in 1..=RINGS {
        let out = ring as f32 / RINGS as f32;
        let fade = (1.0 - out * out).powi(2);
        for spoke in 0..SPOKES {
            let (s, c) = (spoke as f32 / SPOKES as f32 * std::f32::consts::TAU).sin_cos();
            mesh.vertices.push(vertex(
                centre + vec2(c * radii.x, s * radii.y) * out,
                colour.gamma_multiply(fade),
            ));
            let next = (spoke + 1) % SPOKES;
            let at = |ring: u32, spoke: u32| 1 + (ring - 1) * SPOKES + spoke;
            if ring == 1 {
                mesh.indices.extend([0, at(1, spoke), at(1, next)]);
            } else {
                let (a, b) = (at(ring - 1, spoke), at(ring - 1, next));
                let (c, d) = (at(ring, spoke), at(ring, next));
                mesh.indices.extend([a, b, c, b, c, d]);
            }
        }
    }
    painter.add(mesh);
}

/// The way out of a clockwise outline at the point between these two.
pub(crate) fn outward(before: Vec2, after: Vec2) -> Vec2 {
    let along = (after - before).normalized();
    vec2(along.y, -along.x)
}

/// A band along a closed outline, `colour` on the line and nothing `width` away from it;
/// outside it for a positive width, inside for a negative one. The points run clockwise;
/// `reach` is the most each may go outward (`crate::board::reach`).
pub(crate) fn band(
    painter: &Painter,
    outline: &[Pos2],
    reach: impl Fn(usize) -> f32,
    width: f32,
    colour: Color32,
) {
    let n = outline.len();
    let mut mesh = Mesh::default();
    for i in 0..n {
        let outward = outward(
            outline[(i + n - 1) % n].to_vec2(),
            outline[(i + 1) % n].to_vec2(),
        );
        mesh.vertices.push(vertex(outline[i], colour));
        mesh.vertices.push(vertex(
            outline[i] + outward * width.min(reach(i)),
            Color32::TRANSPARENT,
        ));
        let (a, b) = (2 * i as u32, 2 * ((i + 1) % n) as u32);
        mesh.indices.extend([a, a + 1, b, a + 1, b, b + 1]);
    }
    painter.add(mesh);
}

/// One keycap: where it is, how it is turned, and how much its corners lose.
pub(crate) struct Cap {
    pub centre: Pos2,
    pub half: Vec2,
    pub angle: f32,
    pub cut: f32,
}

impl Cap {
    fn point(&self, x: f32, y: f32) -> Pos2 {
        let (s, c) = self.angle.sin_cos();
        self.centre + vec2(x * c - y * s, x * s + y * c)
    }
    /// The corner points, clockwise from the upper left, each with its height on the cap
    /// from 0 at the upper edge to 1 at the lower one.
    fn corners(&self) -> [(Pos2, f32); 8] {
        let Vec2 { x, y } = self.half;
        let cut = self.cut.clamp(0.0, self.half.min_elem());
        [
            (-x, cut - y),
            (cut - x, -y),
            (x - cut, -y),
            (x, cut - y),
            (x, y - cut),
            (x - cut, y),
            (cut - x, y),
            (-x, y - cut),
        ]
        .map(|(px, py)| (self.point(px, py), (py / y + 1.0) / 2.0))
    }
    pub(crate) fn face(&self, painter: &Painter, [top, bottom]: [Color32; 2], edge: Stroke) {
        let points = self.corners();
        let mut mesh = Mesh::default();
        mesh.vertices
            .extend(points.iter().map(|(p, t)| vertex(*p, mix(top, bottom, *t))));
        for i in 1..points.len() as u32 - 1 {
            mesh.indices.extend([0, i, i + 1]);
        }
        painter.add(mesh);
        // The line also smooths the mesh's bare edge.
        painter.add(Shape::closed_line(points.map(|(p, _)| p).to_vec(), edge));
    }
    /// Light leaking out from under the cap.
    pub(crate) fn halo(&self, painter: &Painter, reach: f32, colour: Color32) {
        let rect =
            Rect::from_center_size(self.centre, (self.half + Vec2::splat(reach * 0.45)) * 2.0);
        painter.add(
            RectShape::filled(
                rect,
                CornerRadius::same((self.cut + reach * 0.4) as u8),
                colour,
            )
            .with_blur_width(reach)
            .with_angle(self.angle),
        );
    }
}

impl Look {
    /// The hexagon mesh over a surface, in the lamp's colour.
    fn mesh(&self, painter: &Painter, rect: Rect) {
        let Some(texture) = &self.mesh else {
            return;
        };
        // One tile pixel per screen pixel, whatever the desktop's scale.
        let tile = TILE.map(|n| n as f32 / painter.pixels_per_point());
        let uv = Rect::from_min_size(Pos2::ZERO, rect.size() / Vec2::from(tile));
        let colour = self.light.line.gamma_multiply(0.157 * self.theme.mesh);
        painter.image(texture.id(), rect, uv, colour);
    }

    /// The ground of the bar along the top, with the lamp's light along its lower edge.
    pub(crate) fn bar(&self, painter: &Painter, rect: Rect) {
        vertical(painter, rect, self.theme.bar);
        self.mesh(painter, rect);
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), 1.0));
        painter.rect_filled(top, 0.0, Color32::from_white_alpha(18));
        let spill = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 14.0), rect.max);
        let glow = self.light.shine(0.22 * self.theme.bleed);
        vertical(painter, spill, [Color32::TRANSPARENT, glow]);
        let edge = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
        hairline(painter, edge, self.light.line);
    }

    /// The surface the pad lies on, lit around `pad` by its backlight.
    pub(crate) fn desk(&self, painter: &Painter, rect: Rect, pad: Rect) {
        let [middle, corners] = self.theme.desk;
        painter.rect_filled(rect, 0.0, corners);
        radial(
            painter,
            pad.center(),
            rect.size().max(pad.size()) * 0.75,
            middle,
        );
        self.mesh(painter, rect);
        let lamp = self.light.shine(0.55 * self.theme.pool);
        let above = pad.center() - vec2(0.0, pad.height() * 0.14);
        radial(
            painter,
            above,
            vec2(pad.width() * 0.95, pad.height() * 0.72),
            lamp,
        );
    }

    /// The accent around the text box being typed into. Called after everything is drawn.
    pub(crate) fn focus_ring(&self, ctx: &egui::Context) {
        let Some(id) = ctx.memory(|m| m.focused()) else {
            return;
        };
        if egui::text_edit::TextEditState::load(ctx, id).is_none() {
            return;
        }
        if let Some(field) = ctx.read_response(id) {
            ctx.layer_painter(field.layer_id).rect_stroke(
                field.rect,
                0,
                Stroke::new(1.0, self.light.line),
                egui::StrokeKind::Inside,
            );
        }
    }

    /// A tab of the bar: words, and the lamp under the one that is open.
    pub(crate) fn tab(&self, ui: &mut Ui, selected: bool, label: &str) -> Response {
        let words = if selected {
            Color32::WHITE
        } else {
            self.theme.quiet
        };
        let r = ui.add(
            egui::Button::new(
                egui::RichText::new(label)
                    .font(super::medium(14.0))
                    .color(words),
            )
            .frame(false)
            .selected(selected),
        );
        let line = Rect::from_min_max(
            pos2(r.rect.left(), r.rect.bottom() + 1.0),
            pos2(r.rect.right(), r.rect.bottom() + 3.0),
        );
        if selected {
            let glow = self.light.shine(0.8 * self.theme.bleed);
            ui.painter()
                .add(RectShape::filled(line.expand(3.0), 3, glow).with_blur_width(8.0));
            ui.painter().rect_filled(line, 1.0, self.light.line);
        } else if r.hovered() {
            ui.painter().rect_filled(line, 1.0, self.theme.outline);
        }
        r
    }
}
