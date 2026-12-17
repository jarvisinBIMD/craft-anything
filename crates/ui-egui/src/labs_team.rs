//! The Labs team: the bots of Altair's Konoha "Labs" room who work Study, Build and Check.
//! Altair writes who sits in the room (`labs-team.json`); this screen shows them and the part of
//! a job each one takes. Who is in the room is changed in Altair (the Hokage can move them).

use crate::i18n::tr;
use crate::theme::{self, Tokens};
use crate::{CraftApp, widgets};
use craft_anything_engine::settings::{LabsBot, labs_team};
use egui::{Color32, RichText, Sense, Ui, Vec2};

/// Used until Altair has written the team.
fn fallback() -> Vec<LabsBot> {
    [("orochimaru", "Orochimaru", "Head of Labs", "Lead"), ("kabuto", "Kabuto", "Researcher", "Study"), ("kidomaru", "Kidomaru", "Builder", "Build"), ("karin", "Karin", "Checker", "Check")]
        .into_iter()
        .map(|(id, name, role, phase)| LabsBot { id: id.into(), name: name.into(), role: role.into(), phase: phase.into(), on: true, color: None, face: None })
        .collect()
}

/// The team, re-read from Altair's file every few seconds, not every frame.
pub fn team(ctx: &egui::Context) -> Vec<LabsBot> {
    let id = egui::Id::new("labs-team-cache");
    let now = ctx.input(|i| i.time);
    if let Some((at, cached)) = ctx.data(|d| d.get_temp::<(f64, std::sync::Arc<Vec<LabsBot>>)>(id))
        && now - at < 3.0
    {
        return (*cached).clone();
    }
    let fresh = labs_team().unwrap_or_else(fallback);
    ctx.data_mut(|d| d.insert_temp(id, (now, std::sync::Arc::new(fresh.clone()))));
    fresh
}

fn colour_of(b: &LabsBot, i: usize) -> Color32 {
    b.color.as_deref().and_then(theme::color_from_hex).unwrap_or(theme::FACE_COLORS[i % theme::FACE_COLORS.len()])
}

/// A round face: the picture Altair gave, else the bot's initial on its colour.
pub fn face(ui: &mut Ui, b: &LabsBot, i: usize, size: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_face(ui, r, b, i);
}

pub fn paint_face(ui: &Ui, r: egui::Rect, b: &LabsBot, i: usize) {
    let size = r.width();
    if let Some(bytes) = &b.face {
        let uri = format!("bytes://labs/{}-{}.img", b.id, bytes.len());
        egui::Image::from_bytes(uri, egui::load::Bytes::Shared(bytes.clone().into()))
            .fit_to_exact_size(Vec2::splat(size))
            .corner_radius(size / 2.0)
            .paint_at(ui, r);
        return;
    }
    ui.painter().circle_filled(r.center(), size / 2.0, colour_of(b, i).gamma_multiply(0.85));
    let initial: String = b.name.chars().take(1).collect();
    let g = widgets::label_galley(ui, &initial, size * 0.45, theme::ON_FACE);
    ui.painter().galley_with_override_text_color(r.center() - g.size() / 2.0, g, theme::ON_FACE);
}

pub fn show(_app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let members = team(ui.ctx());
    let full_w = (ui.available_width() - ui.spacing().scroll.allocated_width()).max(0.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let w = full_w.min(1000.0) - 48.0;
        let pad = ((full_w - w) / 2.0).max(24.0);
        ui.add_space(theme::space::XL);
        ui.horizontal(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.label(theme::heading(tr("Labs team"), theme::TITLE));
                ui.add_space(theme::space::SM);
                ui.label(
                    RichText::new(tr("Who works on a Study, Build and Check. In Altair the Hokage can reassign these bots at any time."))
                        .size(theme::LEAD)
                        .color(t.text_dim),
                );
                ui.add_space(theme::space::LG);
                // Two bots to a row, as cards.
                let gap = theme::space::MD;
                let col_w = (w - gap) / 2.0;
                for pair in members.chunks(2).enumerate() {
                    let (row, bots) = pair;
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (j, b) in bots.iter().enumerate() {
                            let i = row * 2 + j;
                            ui.allocate_ui(Vec2::new(col_w, 0.0), |ui| {
                                widgets::card(&t).inner_margin(theme::pad::ROOMY).show(ui, |ui| {
                                    ui.set_width(col_w - 50.0);
                                    ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        face(ui, b, i, 52.0);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&b.name).font(theme::semibold(theme::LEAD)));
                                            ui.label(RichText::new(&b.role).size(theme::SMALL).color(t.text_dim));
                                        });
                                    });
                                    ui.add_space(theme::space::SM);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(tr("Works on")).size(theme::SMALL).color(t.text_faint));
                                        if b.on {
                                            widgets::pill(ui, &tr(&b.phase), t.accent_ink, t.accent_soft);
                                        } else {
                                            widgets::pill(ui, &tr("Off in Altair"), t.text_faint, t.raised);
                                        }
                                        widgets::pill(ui, "Labs", t.text_dim, t.raised);
                                    });
                                    });
                                });
                            });
                        }
                    });
                    ui.add_space(gap);
                }
                ui.add_space(theme::space::SM);
                ui.label(RichText::new(tr("Open Altair, then Konoha, to move or switch off a bot.")).size(theme::SMALL).color(t.text_faint));
            });
        });
    });
}
