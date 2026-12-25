// SPDX-License-Identifier: GPL-3.0-or-later
//! The editor's top bar: profile choice, views, backlight, LEDs, Save and Revert.
use super::{App, View};
use crate::{daemon, profile_names};
use egui::RichText;
use std::time::{Duration, Instant};

impl App {
    /// Two rows: the profile and what is done to it, then the views and the pad's lights.
    pub(super) fn top_bar(&mut self, ui: &mut egui::Ui) {
        // Narrower than this the two ends of the upper row would meet; it wraps instead.
        let wide = ui.available_width() >= 640.0;
        ui.horizontal_wrapped(|ui| {
            self.profile_controls(ui);
            if wide {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.save_controls(ui);
                });
            } else {
                self.save_controls(ui);
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (view, label, hover) in [
                (View::Board, "Board", "The pad: keys, stick and screen"),
                (
                    View::Windows,
                    "Window rules",
                    "Which profile each program gets when its window has focus, and the M-key switching",
                ),
                (
                    View::Obs,
                    "OBS",
                    "Overlay windows for OBS: the pad with its keys lit as pressed, or the LCD alone",
                ),
            ] {
                let tab = self.look.tab(ui, self.view == view, label);
                if tab.on_hover_text(hover).clicked() {
                    self.show_view(view);
                }
            }
            ui.separator();
            self.light_controls(ui);
        });
        ui.add_space(2.0);
    }
    fn profile_controls(&mut self, ui: &mut egui::Ui) {
        ui.label("Profile");
        let mut pick = None;
        egui::ComboBox::from_id_salt("profile")
            .selected_text(RichText::new(&self.name).strong())
            .show_ui(ui, |ui| {
                for n in profile_names() {
                    if ui.selectable_label(n == self.name, &n).clicked() && n != self.name {
                        pick = Some(n);
                    }
                }
            });
        if let Some(n) = pick {
            self.switch(n);
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.new_name)
                .hint_text("new name")
                .desired_width(90.0),
        );
        let new = ui.button("New (copy)");
        if new
            .on_hover_text("A new profile with this one's settings, under the name typed here")
            .clicked()
        {
            self.create();
        }
        let delete = ui.button("Delete");
        if delete
            .on_hover_text("Deletes this profile's file and switches to another")
            .clicked()
        {
            self.delete();
        }
    }
    /// Save, Revert and Re-send, in that order from wherever the layout starts.
    fn save_controls(&mut self, ui: &mut egui::Ui) {
        let dirty = self.dirty();
        let label = if dirty { "Save *" } else { "Save" };
        let save = if dirty {
            // Something to save: the one button of the bar in the accent.
            egui::Button::new(RichText::new(label).color(self.look.theme.field))
                .fill(self.look.light.line)
        } else {
            egui::Button::new(label)
        };
        let save = ui.add_enabled(dirty, save);
        if save.on_hover_text("Ctrl+S").clicked() {
            self.do_save();
        }
        let revert = ui.add_enabled(dirty, egui::Button::new("Revert"));
        if revert
            .on_hover_text("Back to the saved profile, on the pad too")
            .clicked()
        {
            self.do_revert();
        }
        let resend = ui.button("Re-send");
        if resend
            .on_hover_text("Send the whole profile to the pad again (after the driver restarted)")
            .clicked()
        {
            self.send_all("profile re-sent to the driver");
        }
    }
    fn light_controls(&mut self, ui: &mut egui::Ui) {
        ui.label("Backlight");
        let mut rgb = self.profile.backlight();
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            self.profile.rgb = Some(rgb);
            self.rgb_pending = true;
        }
        // Live while dragging, but at most ten commands a second (each is a journal line),
        // and always once more when the button is released.
        if self.rgb_pending {
            let dragging = ui.input(|i| i.pointer.any_down());
            if !dragging || self.rgb_sent.elapsed() >= Duration::from_millis(100) {
                self.rgb_pending = false;
                self.rgb_sent = Instant::now();
                let r = daemon::send(&format!("rgb {} {} {}\n", rgb[0], rgb[1], rgb[2]));
                self.report(r, "backlight set (live; not saved yet)");
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
        }
        ui.separator();
        ui.label("Lights")
            .on_hover_text("The four small LEDs above the M-keys, as this profile sets them");
        if self.modes.on {
            ui.label(RichText::new("(while no sum is lit)").weak())
                    .on_hover_text(
                    "M-key switching is on: a lit sum takes the LEDs over; MR gives them back to the profile",
                );
        }
        {
            let mut leds = self.profile.leds.unwrap_or(0);
            let mut changed = false;
            for (bit, n) in [(1u8, "M1"), (2, "M2"), (4, "M3"), (8, "MR")] {
                let mut on = leds & bit != 0;
                if ui.checkbox(&mut on, n).changed() {
                    leds = if on { leds | bit } else { leds & !bit };
                    changed = true;
                }
            }
            if changed {
                self.profile.leds = Some(leds);
                let r = daemon::send(&format!("mod {leds}\n"));
                self.report(r, "M-key LEDs set (live; not saved yet)");
            }
        }
    }
}
