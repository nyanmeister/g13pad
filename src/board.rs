// SPDX-License-Identifier: GPL-3.0-or-later
//! The G13 diagram, traced from the product photo shipped with g13-git
//! (/usr/share/doc/g13-git/g13.png, 598x896): every control's centre, size and tilt was read
//! off that image; nominal coordinates are photo pixels minus (50, 80). Drawn with egui's
//! painter and hit-tested for selection. The G-keys fan out: wider pitch and larger keys toward
//! the bottom row, the outer keys tilted and a few pixels higher than the centre ones.
use crate::gui::theme::{
    contrast, medium, mix,
    paint::{band, outward, Cap},
    Look,
};
use crate::keys::action_label;
use crate::profile::Profile;
use egui::{
    epaint::{RectShape, TextShape},
    Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, TextureId, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Key,
    /// Stick zone, live only in KEYS mode.
    Zone,
    /// The stick click: L3 while the analog adapter runs.
    Top,
    /// Drawn for orientation, not bindable (the backlight button).
    Deco,
}

pub struct Spot {
    pub name: &'static str,
    pub centre: Pos2,
    pub size: Vec2,
    /// Tilt in radians, positive = clockwise on screen.
    pub angle: f32,
    pub kind: Kind,
    /// One line for the tooltip.
    pub about: &'static str,
}

/// The photo outline reaches left/above the control origin; `OFF` shifts everything drawn.
pub(crate) const OFF: Vec2 = Vec2::new(32.0, 5.0);
pub(crate) const W: f32 = 575.0;
pub(crate) const H: f32 = 816.0;
pub(crate) const LCD: Rect = Rect::from_min_max(Pos2::new(145.0, 15.0), Pos2::new(355.0, 87.0));
pub(crate) const STICK_CENTRE: Pos2 = Pos2::new(462.0, 478.0);
const STICK_SQUARE: Rect = Rect::from_min_max(Pos2::new(426.0, 442.0), Pos2::new(498.0, 514.0));
/// Coordinates follow the 598×896 upstream product photograph, minus (50, 80).
/// Retain the full palm rest and the thumbstick's asymmetric outer edge.
pub(crate) const OUTLINE: [[f32; 2]; 51] = [
    [117., 0.],
    [173., -3.],
    [277., -3.],
    [383., 0.],
    [409., 10.],
    [439., 31.],
    [464., 63.],
    [484., 110.],
    [508., 191.],
    [524., 243.],
    [529., 264.],
    [527., 280.],
    [515., 304.],
    [457., 374.],
    [484., 402.],
    [504., 436.],
    [516., 477.],
    [519., 511.],
    [514., 540.],
    [501., 557.],
    [439., 588.],
    [454., 621.],
    [474., 662.],
    [477., 695.],
    [472., 723.],
    [458., 747.],
    [393., 770.],
    [328., 790.],
    [264., 799.],
    [199., 788.],
    [121., 766.],
    [42., 742.],
    [19., 724.],
    [7., 693.],
    [5., 672.],
    [12., 650.],
    [107., 528.],
    [120., 493.],
    [117., 460.],
    [-20., 280.],
    [-29., 262.],
    [-27., 245.],
    [-17., 224.],
    [4., 178.],
    [20., 123.],
    [31., 85.],
    [42., 57.],
    [58., 38.],
    [78., 21.],
    [97., 9.],
    [107., 4.],
];

/// Ear clipping preserves the concave waist and stick lobe. egui's polygon fill accepts
/// convex polygons only; feeding it the whole device silently fills across the waist.
fn triangles(points: &[[f32; 2]]) -> Vec<[u32; 3]> {
    let cross = |a: usize, b: usize, c: usize| {
        (points[b][0] - points[a][0]) * (points[c][1] - points[a][1])
            - (points[b][1] - points[a][1]) * (points[c][0] - points[a][0])
    };
    let mut remaining: Vec<usize> = (0..points.len()).collect();
    let mut result = Vec::with_capacity(points.len() - 2);
    while remaining.len() > 3 {
        let ear = (0..remaining.len())
            .find(|&i| {
                let a = remaining[(i + remaining.len() - 1) % remaining.len()];
                let b = remaining[i];
                let c = remaining[(i + 1) % remaining.len()];
                cross(a, b, c) > 0.0
                    && remaining.iter().all(|&p| {
                        p == a
                            || p == b
                            || p == c
                            || cross(a, b, p) < 0.0
                            || cross(b, c, p) < 0.0
                            || cross(c, a, p) < 0.0
                    })
            })
            .expect("device outline must be a simple clockwise polygon");
        let a = remaining[(ear + remaining.len() - 1) % remaining.len()];
        let b = remaining[ear];
        let c = remaining[(ear + 1) % remaining.len()];
        result.push([a as u32, b as u32, c as u32]);
        remaining.remove(ear);
    }
    result.push([
        remaining[0] as u32,
        remaining[1] as u32,
        remaining[2] as u32,
    ]);
    result
}

/// Cuts every corner of a closed line at a quarter of its two sides; twice over, the traced
/// polygon reads as a moulded curve.
fn rounded(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    (0..points.len())
        .flat_map(|i| {
            let ([ax, ay], [bx, by]) = (points[i], points[(i + 1) % points.len()]);
            [0.25, 0.75].map(|t| [ax + (bx - ax) * t, ay + (by - ay) * t])
        })
        .collect()
}

/// How far each point of the edge can be moved outward before the strip between it and its
/// neighbour folds over itself, which in a hollow the two directions soon make it do; near a
/// hollow only gradually more.
fn reach(points: &[[f32; 2]]) -> Vec<f32> {
    let n = points.len();
    let at = |i: usize| Vec2::from(points[i % n]);
    let out = |i: usize| outward(at(i + n - 1), at(i + 1));
    let strip: Vec<f32> = (0..n)
        .map(|i| {
            let side = at(i + 1) - at(i);
            let closing = -(out((i + 1) % n) - out(i)).dot(side.normalized());
            if closing > 0.0 {
                0.9 * side.length() / closing
            } else {
                f32::INFINITY
            }
        })
        .collect();
    let hollow = |i: usize| strip[i].min(strip[(i + n - 1) % n]);
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| hollow(j) + 0.5 * (at(i) - at(j)).length())
                .fold(f32::INFINITY, f32::min)
        })
        .collect()
}

fn spot(
    name: &'static str,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    kind: Kind,
    about: &'static str,
) -> Spot {
    Spot {
        name,
        centre: Pos2::new(cx, cy),
        size: Vec2::new(w, h),
        angle: 0.0,
        kind,
        about,
    }
}

pub fn spots() -> Vec<Spot> {
    // (name, centre x, row) per G-key; rows carry y, key size, arc lift and tilt.
    const G: [(&str, f32, usize); 22] = [
        ("G1", 62.0, 0),
        ("G2", 125.0, 0),
        ("G3", 187.0, 0),
        ("G4", 249.0, 0),
        ("G5", 309.0, 0),
        ("G6", 370.0, 0),
        ("G7", 435.0, 0),
        ("G8", 62.0, 1),
        ("G9", 122.0, 1),
        ("G10", 185.0, 1),
        ("G11", 247.0, 1),
        ("G12", 310.0, 1),
        ("G13", 372.0, 1),
        ("G14", 435.0, 1),
        ("G15", 112.0, 2),
        ("G16", 180.0, 2),
        ("G17", 249.0, 2),
        ("G18", 315.0, 2),
        ("G19", 382.0, 2),
        ("G20", 170.0, 3),
        ("G21", 246.0, 3),
        ("G22", 325.0, 3),
    ];
    const ROWS: [(f32, f32, f32, f32); 4] = [
        // y, width, height, arc lift at the outer keys
        (220.0, 48.0, 38.0, 6.0),
        (275.0, 50.0, 38.0, 8.0),
        (340.0, 55.0, 40.0, 3.0),
        (397.0, 62.0, 42.0, 0.0),
    ];
    let mut v = vec![];
    for (name, cx, row) in G {
        let (y, w, h, lift) = ROWS[row];
        let t = (cx - 249.0) / 187.0; // -1 at G1, +1 at G7
        let mut s = spot(name, cx, y - lift * t * t, w, h, Kind::Key, "G-key");
        s.angle = -3.5f32.to_radians() * t; // outer ends raised
        v.push(s);
    }
    v.push(spot(
        "BD",
        105.0,
        123.0,
        24.0,
        24.0,
        Kind::Key,
        "Round button left of the LCD keys",
    ));
    for (i, n) in ["L1", "L2", "L3", "L4"].iter().enumerate() {
        v.push(spot(
            n,
            177.0 + i as f32 * 49.5,
            123.0,
            44.0,
            13.0,
            Kind::Key,
            "LCD soft key",
        ));
    }
    v.push(spot(
        "LIGHT",
        395.0,
        123.0,
        24.0,
        24.0,
        Kind::Deco,
        "Backlight button (firmware; not bindable)",
    ));
    for (i, n) in ["M1", "M2", "M3", "MR"].iter().enumerate() {
        v.push(spot(
            n,
            137.0 + i as f32 * 75.0,
            157.0,
            66.0,
            13.0,
            Kind::Key,
            "Mode key (has an LED)",
        ));
    }
    v.push(spot(
        "LEFT",
        400.0,
        480.0,
        30.0,
        94.0,
        Kind::Key,
        "Tall button beside the stick",
    ));
    v.push(spot(
        "DOWN",
        467.0,
        548.0,
        80.0,
        34.0,
        Kind::Key,
        "Wide button below the stick",
    ));
    // These thumb buttons follow the sloping sides of the stick well in the photograph.
    v.iter_mut().find(|s| s.name == "LEFT").unwrap().angle = 10_f32.to_radians();
    v.iter_mut().find(|s| s.name == "DOWN").unwrap().angle = -28_f32.to_radians();
    let s = STICK_SQUARE;
    let (x, y, w, h) = (s.min.x, s.min.y, s.width(), s.height());
    let zone = |name, rect: Rect, about| Spot {
        name,
        centre: rect.center(),
        size: rect.size(),
        angle: 0.0,
        kind: Kind::Zone,
        about,
    };
    let r = |x, y, w, h| Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
    v.push(zone(
        "STICK_LEFT",
        r(x, y, w * 0.2, h),
        "Stick zone x 0–0.2 (KEYS mode only)",
    ));
    v.push(zone(
        "STICK_RIGHT",
        r(x + w * 0.8, y, w * 0.2, h),
        "Stick zone x 0.8–1 (KEYS mode only)",
    ));
    let mid = |y0: f32, y1: f32| r(x + w * 0.2, y + h * y0, w * 0.6, h * (y1 - y0));
    v.push(zone(
        "STICK_PAGEUP",
        mid(0.0, 0.1),
        "Stick zone y 0–0.1, full width (KEYS mode only)",
    ));
    v.push(zone(
        "STICK_UP",
        mid(0.1, 0.3),
        "Stick zone y 0.1–0.3, full width (KEYS mode only)",
    ));
    v.push(zone(
        "STICK_DOWN",
        mid(0.7, 0.9),
        "Stick zone y 0.7–0.9, full width (KEYS mode only)",
    ));
    v.push(zone(
        "STICK_PAGEDOWN",
        mid(0.9, 1.0),
        "Stick zone y 0.9–1, full width (KEYS mode only)",
    ));
    v.push(Spot {
        name: "TOP",
        centre: STICK_CENTRE,
        size: Vec2::splat(36.0),
        angle: 0.0,
        kind: Kind::Top,
        about: "Stick click",
    });
    v
}

pub struct Board {
    pub spots: Vec<Spot>,
    pub layout: std::collections::HashMap<String, String>,
    /// The device's edge, its traced corners rounded off, and the triangles that fill it.
    outline: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
    /// How far a glow may reach out from each point of the edge.
    reach: Vec<f32>,
}

fn rot(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

impl Board {
    pub fn new() -> Self {
        let outline = rounded(&rounded(&OUTLINE));
        Board {
            spots: spots(),
            layout: Default::default(),
            triangles: triangles(&outline),
            reach: reach(&outline),
            outline,
        }
    }

    /// Draws the board into the available space, returns the clicked control if any ("LCD"
    /// for the panel) and whether it was a double click. `lcd` is the current LCD image as a texture, if there is one;
    /// `modes_on` shows the M-keys as profile selectors.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &self,
        ui: &mut Ui,
        look: &Look,
        profile: &Profile,
        selected: Option<&str>,
        analog: bool,
        lcd: Option<TextureId>,
        modes_on: bool,
    ) -> Option<(&'static str, bool)> {
        let avail = ui.available_size();
        // Leave room for the instructions, stick controls and LCD-error checkbox below.
        // In a narrow pane two of those wrap.
        let below = if avail.x < 560.0 { 104.0 } else { 78.0 };
        let scale = (avail.x / W).min((avail.y - below) / H).clamp(0.3, 1.6);
        let size = Vec2::new(W, H) * scale;
        let (_, resp) = ui
            .vertical_centered(|ui| ui.allocate_exact_size(size, Sense::click()))
            .inner;
        // The whole pane, not only the drawing's own rectangle: its glow reaches past that.
        let painter = ui.painter().clone();
        let origin = resp.rect.min;
        let map = |p: Pos2| origin + (p.to_vec2() + OFF) * scale;
        let (theme, light) = (&look.theme, &look.light);
        look.desk(&painter, ui.clip_rect(), resp.rect);
        let reach = |i: usize| self.reach[i] * scale;
        // body
        let outline: Vec<Pos2> = self
            .outline
            .iter()
            .map(|[x, y]| map(Pos2::new(*x, *y)))
            .collect();
        let shadow: Vec<Pos2> = outline
            .iter()
            .map(|p| *p + Vec2::new(0.0, 7.0 * scale))
            .collect();
        band(
            &painter,
            &shadow,
            reach,
            16.0 * scale,
            Color32::from_black_alpha(150),
        );
        band(
            &painter,
            &outline,
            reach,
            30.0 * scale,
            light.shine(0.5 * theme.pool * theme.bleed),
        );
        let mesh = egui::Mesh {
            vertices: outline
                .iter()
                .zip(&self.outline)
                .map(|(pos, [_, y])| egui::epaint::Vertex {
                    pos: *pos,
                    uv: egui::epaint::WHITE_UV,
                    color: mix(theme.shell[0], theme.shell[1], (y + OFF.y) / H),
                })
                .collect(),
            indices: self.triangles.iter().flatten().copied().collect(),
            ..Default::default()
        };
        painter.add(mesh);
        band(
            &painter,
            &outline,
            reach,
            -3.0 * scale,
            theme.rim.gamma_multiply(0.25),
        );
        painter.add(Shape::closed_line(outline, Stroke::new(1.2, theme.rim)));
        painter.text(
            map(Pos2::new(250.0, 647.0)),
            Align2::CENTER_CENTER,
            "G13",
            medium(20.0 * scale),
            theme.rim.gamma_multiply(0.7),
        );
        // The light the keys leak onto the body, under all of them so no cap is lit by its
        // neighbour's.
        let cap = |s: &Spot| Cap {
            centre: map(s.centre),
            half: s.size * scale / 2.0,
            angle: s.angle,
            cut: theme.cut * scale * if s.size.y < 16.0 { 0.5 } else { 1.0 },
        };
        let mode_key = |s: &Spot| modes_on && crate::modes::KEYS.contains(&s.name);
        let bound = |s: &Spot| profile.binds.contains_key(s.name) || mode_key(s);
        for s in self.spots.iter().filter(|s| s.kind == Kind::Key) {
            if selected == Some(s.name) {
                cap(s).halo(&painter, 22.0 * scale, light.shine(theme.bleed));
            } else if bound(s) {
                cap(s).halo(&painter, 12.0 * scale, light.shine(0.6 * theme.bleed));
            }
        }
        // LCD
        let lcd_rect = Rect::from_min_max(map(LCD.min), map(LCD.max));
        let hover = resp.hover_pos();
        let lcd_hover = hover.is_some_and(|p| lcd_rect.contains(p));
        let lcd_selected = selected == Some("LCD");
        let reach = if lcd_selected { 26.0 } else { 16.0 } * scale;
        let glow = light.shine(if lcd_selected { 0.9 } else { 0.45 } * theme.bleed);
        painter
            .add(RectShape::filled(lcd_rect.expand(reach * 0.5), 8, glow).with_blur_width(reach));
        painter.rect_filled(lcd_rect.expand(5.0 * scale), 5, theme.key_edge);
        let [dark, lit] = light.glass;
        painter.rect_filled(lcd_rect, 2, dark);
        match lcd {
            Some(id) => {
                // The panel's true aspect inside the bezel. The texture is grey, 28 for a dark
                // pixel and 215 for a lit one; laid on as added light it brings each to what
                // the glass shows for it.
                let img = Rect::from_center_size(
                    lcd_rect.center(),
                    Vec2::new(lcd_rect.width(), lcd_rect.width() * 43.0 / 160.0),
                );
                let add = |lit: u8, dark: u8| {
                    (lit.saturating_sub(dark) as f32 * 255.0 / (215.0 - 28.0)) as u8
                };
                let add = [
                    add(lit.r(), dark.r()),
                    add(lit.g(), dark.g()),
                    add(lit.b(), dark.b()),
                ];
                // What the texture's dark pixels add is taken off the ground first; the strips
                // over and under the picture get it back.
                let under = |dark: u8, add: u8| dark.saturating_sub((add as u32 * 28 / 255) as u8);
                let ground = [
                    under(dark.r(), add[0]),
                    under(dark.g(), add[1]),
                    under(dark.b(), add[2]),
                ];
                let [r, g, b] = [0, 1, 2].map(|c| ground[c] + (add[c] as u32 * 28 / 255) as u8);
                painter.rect_filled(lcd_rect, 2, Color32::from_rgb(r, g, b));
                let [r, g, b] = ground;
                painter.rect_filled(img, 0, Color32::from_rgb(r, g, b));
                painter.image(
                    id,
                    img,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_rgb_additive(add[0], add[1], add[2]),
                );
            }
            None => {
                painter.text(
                    lcd_rect.center(),
                    Align2::CENTER_CENTER,
                    "LCD 160×43",
                    FontId::proportional(12.0 * scale),
                    if contrast(dark, theme.text) >= contrast(dark, theme.field) {
                        theme.text
                    } else {
                        theme.field
                    },
                );
            }
        }
        let lcd_stroke = if lcd_selected {
            Stroke::new(2.5 * scale, light.line)
        } else if lcd_hover {
            Stroke::new(1.0, theme.rim)
        } else {
            Stroke::new(1.0, theme.outline)
        };
        painter.rect_stroke(
            lcd_rect.expand(5.0 * scale),
            5,
            lcd_stroke,
            egui::StrokeKind::Outside,
        );
        let mut clicked = None;
        if lcd_hover {
            resp.clone()
                .on_hover_text("LCD 160×43: click to choose its picture");
            if resp.clicked() {
                clicked = Some(("LCD", false));
            }
        }
        // stick well and cap
        let well =
            Rect::from_min_max(map(STICK_SQUARE.min), map(STICK_SQUARE.max)).expand(4.0 * scale);
        painter.rect(
            well,
            0,
            theme.field,
            Stroke::new(1.0, theme.outline),
            egui::StrokeKind::Outside,
        );
        // The dish the stick stands in, while it is a controller and has no zones to press.
        if analog {
            for (radius, ink) in [(0.46, theme.shell[1]), (0.36, theme.field)] {
                painter.circle(
                    well.center(),
                    well.width() * radius,
                    ink,
                    Stroke::new(1.0, theme.outline),
                );
            }
        }
        // The small lamps over the M-keys. With M-key switching on they show the lit sum, which
        // only the watcher knows.
        if !modes_on {
            for (i, x) in [137.0, 212.0, 287.0, 362.0].into_iter().enumerate() {
                let on = profile.leds.unwrap_or(0) & (1 << i) != 0;
                let c = map(Pos2::new(x, 144.0));
                if on {
                    let glow = Rect::from_center_size(c, Vec2::splat(10.0 * scale));
                    painter.add(
                        RectShape::filled(glow, 5, theme.fault.gamma_multiply(0.5))
                            .with_blur_width(8.0 * scale),
                    );
                }
                let ink = if on { theme.fault } else { theme.key_edge };
                painter.circle_filled(c, 2.2 * scale, ink);
            }
        }
        for s in &self.spots {
            let c = map(s.centre);
            let half = s.size * scale / 2.0;
            let locked = analog && s.kind == Kind::Top;
            let inert = analog && s.kind == Kind::Zone;
            let is_sel = selected == Some(s.name);
            let is_hover = hover.is_some_and(|p| {
                let q = rot(p - c, -s.angle);
                match s.kind {
                    Kind::Top => q.length() <= half.x,
                    _ => q.x.abs() <= half.x && q.y.abs() <= half.y,
                }
            });
            let action = profile.binds.get(s.name).map(String::as_str);
            let mode_key = mode_key(s);
            let bound = bound(s) && !inert && s.kind != Kind::Deco;
            let warm = |c: Color32| {
                let c = if is_hover { mix(c, theme.rim, 0.3) } else { c };
                if is_sel && !inert {
                    mix(c, light.line, 0.85)
                } else if bound {
                    theme.lit_cap(c, light.deep, light.power * if locked { 0.5 } else { 1.0 })
                } else {
                    c
                }
            };
            let face = theme.key.map(warm);
            let stroke = if is_sel {
                Stroke::new(2.0 * scale, light.line)
            } else if inert || s.kind == Kind::Deco {
                Stroke::new(1.0, theme.key_edge)
            } else {
                Stroke::new(
                    1.0,
                    mix(
                        theme.outline,
                        light.lamp,
                        if bound { 0.35 * light.power } else { 0.0 },
                    ),
                )
            };
            let round = s.kind == Kind::Top || (s.kind != Kind::Zone && s.size.x == s.size.y);
            if round {
                painter.circle(c, half.x, face[1], stroke);
                painter.circle_filled(c, half.x * 0.78, face[0]);
            } else if s.kind == Kind::Zone {
                // While the stick is a controller its zones are only the well around it.
                if !inert || is_sel || is_hover {
                    let r = Rect::from_center_size(c, half * 2.0);
                    painter.rect(r, 2, face[1], stroke, egui::StrokeKind::Inside);
                }
            } else {
                cap(s).face(&painter, face, stroke);
            }
            // The key's own name is the quiet one of its two words; what it sends is lit.
            let (name_ink, fg) = if is_sel && !inert {
                (theme.field, theme.field)
            } else if bound {
                (light.on_key, mix(light.line, Color32::WHITE, 0.75))
            } else {
                (theme.quiet, theme.quiet)
            };
            let shown = if locked {
                profile
                    .gamepad
                    .unwrap_or_default()
                    .click
                    .label()
                    .to_string()
            } else if mode_key {
                match s.name {
                    "M1" => "+1",
                    "M2" => "+2",
                    "M3" => "+4",
                    _ => "clear",
                }
                .to_string()
            } else if s.kind == Kind::Deco || (s.kind == Kind::Zone && inert) {
                String::new()
            } else {
                action
                    .map(|a| {
                        if let Some(k) = crate::run::key_of_binding(a) {
                            // The program's own name on the key, when the profile has it.
                            return profile
                                .runs
                                .get(k)
                                .map(|r| r.program.name().to_string())
                                .unwrap_or_else(|| "Program".into());
                        }
                        if let Some(action) = crate::audio::Action::from_binding(a) {
                            match action {
                                crate::audio::Action::MicToggle => "Mic",
                                crate::audio::Action::MicMute => "Mute",
                                crate::audio::Action::MicUnmute => "Open",
                                crate::audio::Action::MicUp => "Mic+",
                                crate::audio::Action::MicDown => "Mic-",
                                crate::audio::Action::OutputToggle => "Out",
                                crate::audio::Action::VolumeUp => "Vol+",
                                crate::audio::Action::VolumeDown => "Vol-",
                            }
                            .to_string()
                        } else if crate::gamepad::button_label(a).is_some() {
                            match a {
                                "PAD_UP" => "D-Up",
                                "PAD_DOWN" => "D-Down",
                                "PAD_LEFT" => "D-Left",
                                "PAD_RIGHT" => "D-Right",
                                _ => a.strip_prefix("PAD_").unwrap(),
                            }
                            .to_string()
                        } else {
                            action_label(a, &self.layout)
                        }
                    })
                    .unwrap_or_else(|| "—".into())
            };
            let name = match s.name.strip_prefix("STICK_") {
                Some("PAGEUP") => "PGUP",
                Some("PAGEDOWN") => "PGDN",
                Some(z) => z,
                None => s.name,
            };
            let big = s.kind == Kind::Key && s.size.y >= 30.0;
            if big {
                // name top-left, binding bottom-centre, both in the key's tilted frame
                let nf = medium(10.0 * scale);
                let galley = painter.layout_no_wrap(name.to_string(), nf, name_ink);
                // Clear of the cut corner, or in the middle of a key too narrow for that.
                let (left, wide) = (-half.x + 7.0 * scale, galley.size().x);
                let from_left = if left + wide <= -left {
                    left
                } else {
                    -wide / 2.0
                };
                let pos = c + rot(Vec2::new(from_left, -half.y + 2.0 * scale), s.angle);
                painter.add(TextShape::new(pos, galley, name_ink).with_angle(s.angle));
                let galley = fitted(&painter, &shown, s.size.x - 6.0, scale, fg);
                let size = galley.size();
                let pos = c + rot(
                    Vec2::new(-size.x / 2.0, half.y - size.y - 2.0 * scale),
                    s.angle,
                );
                painter.add(TextShape::new(pos, galley, fg).with_angle(s.angle));
            } else {
                let text = match s.kind {
                    Kind::Deco => String::new(),
                    Kind::Zone if inert => String::new(),
                    Kind::Top => format!("{name}: {shown}"),
                    _ if s.size.y < 16.0 || s.kind == Kind::Zone => format!("{name}: {shown}"),
                    _ => format!("{name}\n{shown}"),
                };
                let font = medium(9.0 * scale);
                if s.size.y > s.size.x * 1.5 {
                    // narrow and tall: rotated text, read bottom to top
                    let galley = painter.layout_no_wrap(clip(&text, s.size.y / 5.2), font, fg);
                    let pos = c + Vec2::new(-galley.size().y / 2.0, galley.size().x / 2.0);
                    painter.add(
                        TextShape::new(pos, galley, fg).with_angle(-std::f32::consts::FRAC_PI_2),
                    );
                } else {
                    let max = if text.contains('\n') {
                        s.size.x / 4.6
                    } else {
                        s.size.x / 5.0
                    };
                    let text = text
                        .split('\n')
                        .map(|l| clip(l, max))
                        .collect::<Vec<_>>()
                        .join("\n");
                    painter.text(c, Align2::CENTER_CENTER, text, font, fg);
                }
            }
            if is_hover {
                let extra = if locked {
                    " — a game controller in this profile; click to set it up"
                } else if inert {
                    " — inactive while the analog adapter runs"
                } else {
                    ""
                };
                let full = action.map(|a| format!("\n{a}")).unwrap_or_default();
                resp.clone()
                    .on_hover_text(format!("{}: {}{}{}", s.name, s.about, extra, full));
                if resp.clicked() && s.kind != Kind::Deco {
                    clicked = Some((s.name, resp.double_clicked()));
                }
            }
        }
        clicked
    }
}

/// A binding's label at the largest of four sizes that fits a key `width` wide, clipped
/// when even the smallest does not.
fn fitted(
    painter: &egui::Painter,
    text: &str,
    width: f32,
    scale: f32,
    ink: Color32,
) -> std::sync::Arc<egui::Galley> {
    for size in [14.0, 12.0, 10.0, 8.5] {
        let galley = painter.layout_no_wrap(text.to_string(), medium(size * scale), ink);
        if galley.size().x <= width * scale {
            return galley;
        }
    }
    painter.layout_no_wrap(clip(text, width / 5.6), medium(10.0 * scale), ink)
}

fn clip(text: &str, max_chars: f32) -> String {
    let max = max_chars.max(3.0) as usize;
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rounded_body_is_filled_once_and_only_inside() {
        let board = Board::new();
        let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        };
        assert_eq!(board.triangles.len(), board.outline.len() - 2);
        // Shoelace area of the outline against the sum of its triangles: overlaps, gaps and a
        // triangle across the waist all make the sum larger or smaller.
        let o = &board.outline;
        let outline: f32 = (0..o.len())
            .map(|i| cross([0.0, 0.0], o[i], o[(i + 1) % o.len()]) / 2.0)
            .sum();
        let filled: f32 = board
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| o[i as usize]);
                cross(a, b, c).abs() / 2.0
            })
            .sum();
        assert!(
            (outline - filled).abs() < outline * 0.00001,
            "{outline} {filled}"
        );
        // At the width the glow is drawn, no strip of it is folded over.
        let n = o.len();
        let out = |i: usize| {
            let [a, b, c] = [i + n - 1, i, i + 1].map(|k| Vec2::from(o[k % n]));
            b + outward(a, c) * board.reach[i % n].min(30.0)
        };
        for i in 0..n {
            let side = Vec2::from(o[(i + 1) % n]) - Vec2::from(o[i]);
            assert!(
                (out(i + 1) - out(i)).dot(side) > 0.0,
                "folded at {:?}",
                o[i]
            );
        }
        // The glow is held back in the waist's hollow and nowhere near the straight top.
        let nearest = |x: f32, y: f32| {
            (0..o.len())
                .min_by(|&i, &j| {
                    let d = |k: usize| (o[k][0] - x).hypot(o[k][1] - y);
                    d(i).total_cmp(&d(j))
                })
                .unwrap()
        };
        assert!(board.reach[nearest(439.0, 588.0)] < 30.0);
        assert!(board.reach[nearest(225.0, -3.0)] > 60.0);
    }
}
