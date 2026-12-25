// SPDX-License-Identifier: GPL-3.0-or-later
//! The editor's look, in one place.
//!
//! There is one look and no setting for it: black, keycaps with cut corners, a hexagon mesh,
//! and the backlight turned up. To change it, edit `Theme::built_in`: every colour of the
//! chrome and of the drawn pad is a line there, and `Theme` says beside each what it colours.
//! The numbers at the end set the corners and how far the light goes. The tests at the foot
//! of this file say when words stop being readable. `tools/preview-editor.sh` opens the
//! result away from the pad.
//!
//! One colour is not in the list: the accent. The pad has a single backlight, every profile
//! carries its colour, and the window is lit by the same lamp, so `Light` works the accent
//! out of the active profile. A lamp can be dim, black or nearly the colour of the chrome;
//! `Light` keeps its hue and moves its brightness until words, rings and fills are readable.
//!
//! Nothing here moves by itself: a look that asks for repaints costs CPU while the window
//! sits idle.
use crate::glass::{to_linear, Glass, Rgb};
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke};

pub(crate) mod paint;

#[derive(Clone, Debug)]
pub(crate) struct Theme {
    /// The right-hand pane, menus and tips.
    pub window: Color32,
    /// The bar along the top, from its upper edge to its lower one, and the status line.
    pub bar: [Color32; 2],
    /// Behind the pad: the middle of the pane, and its corners.
    pub desk: [Color32; 2],
    /// Text boxes, tick boxes, the slots of sliders.
    pub field: Color32,
    /// A button at rest, under the pointer, held down.
    pub button: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    /// Lines around buttons and boxes and between panes.
    pub outline: Color32,
    pub text: Color32,
    /// The quieter words: notes, key numbers of unbound keys.
    pub quiet: Color32,
    /// Something failed.
    pub fault: Color32,
    /// Something will not work the way it is set.
    pub caution: Color32,
    /// The pad's body from top to bottom, and the light its rim catches.
    pub shell: [Color32; 2],
    pub rim: Color32,
    /// A keycap from its upper edge to its lower one, and its edge.
    pub key: [Color32; 2],
    pub key_edge: Color32,

    /// How much is cut off a keycap's corners, in the drawing's units. Buttons and boxes are
    /// square.
    pub cut: f32,
    /// 0 to 1: how much of the lamp shows through a bound keycap.
    pub lit: f32,
    /// 0 to 1: how much of it leaks out around the keycap.
    pub bleed: f32,
    /// 0 to 1: how much of it falls on the desk behind the pad.
    pub pool: f32,
    /// 0 to 1: how strongly the hexagon mesh shows on the bar and the desk.
    pub mesh: f32,
}

const fn grey(v: u8) -> Color32 {
    Color32::from_gray(v)
}
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Theme {
    pub(crate) const fn built_in() -> Self {
        Theme {
            window: rgb(0x0d, 0x0e, 0x0f),
            bar: [rgb(0x12, 0x13, 0x14), rgb(0x06, 0x07, 0x07)],
            desk: [rgb(0x0c, 0x0d, 0x0e), rgb(0x03, 0x03, 0x04)],
            field: rgb(0x04, 0x05, 0x05),
            button: rgb(0x1d, 0x1f, 0x21),
            hover: rgb(0x2b, 0x2e, 0x31),
            pressed: rgb(0x12, 0x13, 0x15),
            outline: rgb(0x34, 0x38, 0x3b),
            text: rgb(0xd6, 0xda, 0xdc),
            quiet: rgb(0x8d, 0x94, 0x98),
            fault: rgb(0xff, 0x7d, 0x66),
            caution: rgb(0xf0, 0xb4, 0x4c),
            shell: [rgb(0x15, 0x16, 0x18), rgb(0x08, 0x09, 0x0a)],
            rim: rgb(0x4a, 0x50, 0x54),
            key: [rgb(0x0f, 0x10, 0x11), rgb(0x08, 0x08, 0x09)],
            key_edge: grey(0),
            cut: 8.0,
            lit: 0.30,
            bleed: 1.0,
            pool: 0.8,
            mesh: 1.0,
        }
    }

    /// The face of a bound key: the lamp, in its deep shade, showing through the cap.
    pub(crate) fn lit_cap(&self, face: Color32, deep: Color32, power: f32) -> Color32 {
        mix(face, deep, self.lit * power)
    }

    /// Dresses egui's own widgets.
    fn apply(&self, ctx: &egui::Context, light: &Light) {
        let mut v = egui::Visuals::dark();
        v.panel_fill = self.window;
        v.window_fill = self.window;
        v.window_stroke = Stroke::new(1.0, self.outline);
        v.extreme_bg_color = self.field;
        v.text_edit_bg_color = Some(self.field);
        v.faint_bg_color = mix(self.window, Color32::WHITE, 0.03);
        v.weak_text_color = Some(self.quiet);
        v.warn_fg_color = self.caution;
        v.error_fg_color = self.fault;
        v.hyperlink_color = light.line;
        v.selection.bg_fill = light.line;
        // egui writes a chosen row's words in this stroke's colour. It also rings a focused
        // text box with it, dark on dark: `Look::focus_ring` draws one that shows.
        v.selection.stroke = Stroke::new(1.0, self.field);
        v.text_cursor.stroke.color = light.line;
        v.slider_trailing_fill = true;
        let round = CornerRadius::ZERO;
        v.window_corner_radius = round;
        v.menu_corner_radius = round;
        let w = &mut v.widgets;
        for (state, fill, edge, words) in [
            (&mut w.noninteractive, self.window, self.outline, self.text),
            (&mut w.inactive, self.button, self.outline, self.text),
            (&mut w.hovered, self.hover, light.line, Color32::WHITE),
            (&mut w.active, self.pressed, light.line, Color32::WHITE),
            (&mut w.open, self.pressed, self.outline, Color32::WHITE),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, edge);
            state.fg_stroke.color = words;
            state.corner_radius = round;
            state.expansion = 0.0;
        }
        // Tick boxes and slider slots are wells, not buttons.
        w.inactive.bg_fill = self.field;
        // The tick itself.
        w.inactive.fg_stroke = Stroke::new(1.5, self.text);
        ctx.set_theme(egui::Theme::Dark);
        ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.visuals = v;
            style.spacing.button_padding = egui::vec2(7.0, 2.0);
            style
                .text_styles
                .insert(egui::TextStyle::Heading, medium(20.0));
        });
    }
}

/// What the backlight does to the window: the accent, in the shades the chrome needs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Light {
    /// The lamp's hue at full power; paint it with `Color32::gamma_multiply(power * ..)`.
    pub lamp: Color32,
    /// How bright the profile sets the lamp, 0 (off) to 1, as the eye takes it.
    pub power: f32,
    /// The accent: words, rings and hairlines on the chrome, and what is behind a chosen thing,
    /// under words in `Theme::field`.
    pub line: Color32,
    /// The lamp's hue, dark enough for white words on it.
    pub deep: Color32,
    /// The name of a bound key, on its lit cap.
    pub on_key: Color32,
    /// The LCD's dark and lit pixels.
    pub glass: [Color32; 2],
}

impl Light {
    /// A colour used for words has at least this contrast with what is behind it (WCAG AA).
    const READABLE: f32 = 4.5;

    pub(crate) fn new(theme: &Theme, glass: &Glass, led: Rgb) -> Self {
        let (dark, lit) = glass.pair(led);
        let top = dark.into_iter().max().unwrap_or(0);
        let lamp = if top == 0 {
            grey(0xc8)
        } else {
            let [r, g, b] = dark.map(|c| (c as u32 * 255 / top as u32) as u8);
            rgb(r, g, b)
        };
        let line = until(lamp, Color32::WHITE, |c| {
            contrast(c, theme.window) >= Self::READABLE
                && contrast(c, theme.key[0]) >= Self::READABLE
        });
        let deep = until(lamp, Color32::BLACK, |c| {
            contrast(c, Color32::WHITE) >= Self::READABLE
        });
        let power = (top as f32 / 255.0).sqrt();
        let cap = theme.lit_cap(theme.key[0], deep, power);
        Light {
            lamp,
            power,
            line,
            deep,
            on_key: until(line, Color32::WHITE, |c| contrast(c, cap) >= Self::READABLE),
            glass: if top == 0 {
                // On the pad nothing shows; here the picture is still being worked on.
                [grey(0x1c), grey(0x9a)]
            } else {
                [dark, lit].map(|[r, g, b]| rgb(r, g, b))
            },
        }
    }

    /// The lamp's light at a strength of 0 to 1, for laying over a surface.
    pub(crate) fn shine(&self, strength: f32) -> Color32 {
        self.lamp
            .gamma_multiply((strength * self.power).clamp(0.0, 1.0))
    }
}

/// The theme and the light it stands in now.
pub(crate) struct Look {
    pub theme: Theme,
    pub light: Light,
    glass: Glass,
    /// The backlight `light` was worked out for; none before the first frame.
    led: Option<Rgb>,
    mesh: Option<egui::TextureHandle>,
}

impl Look {
    pub(crate) fn new() -> Self {
        let theme = Theme::built_in();
        let glass = Glass::load();
        Look {
            light: Light::new(&theme, &glass, [0; 3]),
            theme,
            glass,
            led: None,
            mesh: None,
        }
    }

    /// Follows the profile's backlight. Cheap when it has not changed.
    pub(crate) fn follow(&mut self, ctx: &egui::Context, led: Rgb) {
        if self.led == Some(led) {
            return;
        }
        self.led = Some(led);
        self.light = Light::new(&self.theme, &self.glass, led);
        self.theme.apply(ctx, &self.light);
        if self.mesh.is_none() {
            self.mesh = Some(paint::mesh_texture(ctx));
        }
    }
}

/// The editor's typeface before egui's own ones, which stay as fallbacks for its symbols.
/// The LCD's text is drawn with `crate::fonts` alone and does not change with it.
pub(crate) fn fonts(layout_characters: &str) -> FontDefinitions {
    let mut fonts = crate::fonts::with_characters(layout_characters);
    let egui_own = fonts.families[&FontFamily::Proportional].clone();
    for (name, family, bytes) in [
        (
            "editor",
            FontFamily::Proportional,
            include_bytes!("../../assets/fonts/Roboto-Regular-subset.ttf").as_slice(),
        ),
        (
            "editor-medium",
            medium(1.0).family,
            include_bytes!("../../assets/fonts/Roboto-Medium-subset.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        let mut chain = vec![name.to_string()];
        chain.extend(egui_own.iter().cloned());
        // The only one of them with arrows.
        chain.push("Hack".into());
        fonts.families.insert(family, chain);
    }
    fonts
}

/// The heavier weight, for keycaps, tabs and headings.
pub(crate) fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("editor-medium".into()))
}

pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// `from` moved toward `to` in small steps, no further than `enough` asks.
fn until(from: Color32, to: Color32, enough: impl Fn(Color32) -> bool) -> Color32 {
    (0..=32)
        .map(|step| mix(from, to, step as f32 / 32.0))
        .find(|c| enough(*c))
        .unwrap_or(to)
}

fn luminance(c: Color32) -> f32 {
    0.2126 * to_linear(c.r()) + 0.7152 * to_linear(c.g()) + 0.0722 * to_linear(c.b())
}

/// The WCAG contrast ratio of two opaque colours, 1 to 21.
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_matches_the_published_ratios() {
        // Worked examples of the WCAG definition, not values read off this code.
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(grey(0x77), Color32::WHITE) - 4.48).abs() < 0.01);
        assert!((contrast(rgb(255, 0, 0), Color32::WHITE) - 4.00).abs() < 0.01);
        assert_eq!(contrast(grey(9), grey(9)), 1.0);
    }

    #[test]
    fn every_backlight_gives_a_readable_accent() {
        let theme = Theme::built_in();
        let steps = [0u8, 1, 8, 19, 63, 127, 200, 255];
        for glass in [Glass::default(), Glass::parse("# no translation\n")] {
            for i in 0..steps.len().pow(3) {
                let (r, g, b) = (steps[i % 8], steps[i / 8 % 8], steps[i / 64]);
                let light = Light::new(&theme, &glass, [r, g, b]);
                let what = format!("backlight {r} {g} {b}: {light:?}");
                let ratio = |on| contrast(light.line, on);
                assert!(ratio(theme.window) >= 4.5, "line: {what}");
                assert!(ratio(theme.key[0]) >= 4.5, "on a key: {what}");
                // A chosen row: the words on it.
                assert!(ratio(theme.field) >= 4.5, "chosen: {what}");
                let cap = theme.lit_cap(theme.key[0], light.deep, light.power);
                assert!(contrast(light.on_key, cap) >= 4.5, "key name: {what}");
            }
        }
    }

    #[test]
    fn the_accent_keeps_the_backlights_hue() {
        let theme = Theme::built_in();
        let plain = Glass::parse("# no translation\n");
        let led = |r, g, b| Light::new(&theme, &plain, [r, g, b]);
        // A dim lamp lights in its own hue at full strength, only fainter.
        assert_eq!(led(0, 0, 51).lamp, rgb(0, 0, 255));
        assert!(led(0, 0, 51).power < led(0, 0, 255).power);
        let red = led(127, 0, 0).line;
        assert!(red.r() > red.g() && red.g() == red.b());
        // Switched off: a neutral accent and no glow at all.
        let off = led(0, 0, 0);
        assert_eq!((off.lamp.r(), off.lamp.b()), (off.lamp.g(), off.lamp.g()));
        assert_eq!(off.shine(1.0), Color32::TRANSPARENT);
        // The picture on the LCD can still be made out.
        assert!(contrast(off.glass[1], off.glass[0]) >= 4.5);
    }

    #[test]
    fn words_are_readable_on_every_surface() {
        let t = Theme::built_in();
        for (what, words, on, least) in [
            ("text on window", t.text, t.window, 7.0),
            ("text on bar", t.text, t.bar[0], 7.0),
            ("text on button", t.text, t.button, 4.5),
            ("quiet on window", t.quiet, t.window, 4.5),
            ("quiet on desk", t.quiet, t.desk[0], 4.5),
            ("quiet on key", t.quiet, t.key[0], 4.5),
            ("fault on bar", t.fault, t.bar[1], 4.5),
            ("caution on window", t.caution, t.window, 4.5),
        ] {
            let got = contrast(words, on);
            assert!(got >= least, "{what} is {got:.2}");
        }
    }
}
