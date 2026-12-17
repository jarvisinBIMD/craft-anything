//! The Labs team: the bots of Altair's Konoha "Labs" room who work Study, Build and Check.
//! Who sits in the room is decided in Altair (the Hokage can move them); this screen shows the
//! team and which part of a job each one takes.

use crate::i18n::tr;
use crate::theme::{self, Tokens};
use crate::{CraftApp, widgets};
use egui::{Color32, RichText, Sense, Ui, Vec2};

/// (name, role, part of a job); the face colours are `theme::FACE_COLORS`, in the same order.
pub const TEAM: [(&str, &str, &str); 4] = [
    ("Orochimaru", "Head of Labs", "Lead"),
    ("Kabuto", "Researcher", "Study"),
    ("Kidomaru", "Builder", "Build"),
    ("Karin", "Checker", "Check"),
];

/// A round face with the bot's initial.
pub fn face(ui: &mut Ui, name: &str, color: Color32, size: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(r.center(), size / 2.0, color.gamma_multiply(0.85));
    let g = widgets::label_galley(ui, &name[..1], size * 0.45, theme::ON_FACE);
    ui.painter().galley_with_override_text_color(r.center() - g.size() / 2.0, g, theme::ON_FACE);
}

pub fn show(_app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(theme::space::XL);
        ui.horizontal(|ui| {
            ui.add_space(theme::space::XL);
            ui.vertical(|ui| {
                ui.set_max_width(900.0);
                ui.label(theme::heading(tr("Labs team"), theme::TITLE));
                ui.add_space(theme::space::SM);
                ui.label(
                    RichText::new(tr("Who works on a Study, Build and Check. In Altair the Hokage can reassign these bots at any time."))
                        .size(theme::LEAD)
                        .color(t.text_dim),
                );
                ui.add_space(theme::space::LG);
                for (i, (name, role, part)) in TEAM.into_iter().enumerate() {
                    let color = theme::FACE_COLORS[i];
                    widgets::card(&t).inner_margin(theme::pad::ROOMY).show(ui, |ui| {
                        ui.set_width(ui.available_width().min(860.0));
                        ui.horizontal(|ui| {
                            face(ui, name, color, 44.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(name).font(theme::semibold(theme::LEAD)));
                                ui.label(RichText::new(tr(role)).size(theme::SMALL).color(t.text_dim));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                widgets::pill(ui, &tr(part), t.accent_ink, t.accent_soft);
                                widgets::pill(ui, "Labs", t.text_dim, t.raised);
                            });
                        });
                    });
                    ui.add_space(theme::space::SM);
                }
                ui.add_space(theme::space::MD);
                ui.label(RichText::new(tr("Open Altair, then Konoha, to move or switch off a bot.")).size(theme::SMALL).color(t.text_faint));
            });
        });
    });
}
