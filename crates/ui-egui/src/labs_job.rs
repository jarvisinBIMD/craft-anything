//! The Labs job from the Altair chat: its tasks and their phases, and what the person sets for it.
//! Altair writes the job (`labs-job.json`) as the Hokage plans it; the setup (goal, target, mode,
//! pause, tasks to skip) is written here (`labs-setup.json`) and Altair gives it to each Labs bot
//! before its turn. Nothing here polls: the file is read again when a frame is drawn, at most every
//! few seconds.

use crate::i18n::tr;
use crate::theme::{self, Tokens};
use crate::{CraftApp, widgets};
use craft_anything_engine::settings::{LabsJob, LabsSetup, labs_job, labs_setup, write_labs_setup};
use egui::{RichText, Ui};

/// The job, re-read every few seconds, not every frame.
pub fn job(ctx: &egui::Context) -> Option<LabsJob> {
    let id = egui::Id::new("labs-job-cache");
    let now = ctx.input(|i| i.time);
    if let Some((at, cached)) = ctx.data(|d| d.get_temp::<(f64, std::sync::Arc<Option<LabsJob>>)>(id))
        && now - at < 3.0
    {
        return (*cached).clone();
    }
    let fresh = labs_job();
    ctx.data_mut(|d| d.insert_temp(id, (now, std::sync::Arc::new(fresh.clone()))));
    fresh
}

/// (phases done, phases in all) over every task.
pub fn progress(j: &LabsJob) -> (usize, usize) {
    j.tasks.iter().fold((0, 0), |(d, n), t| (d + t.done.min(t.phases.len()), n + t.phases.len()))
}

fn bot_name(ctx: &egui::Context, id: &str) -> String {
    crate::labs_team::team(ctx).into_iter().find(|b| b.id == id).map(|b| b.name).unwrap_or_else(|| id.to_string())
}

/// The setup as typed; kept between frames, written when it changes.
fn edited(ctx: &egui::Context) -> LabsSetup {
    let id = egui::Id::new("labs-setup-draft");
    ctx.data_mut(|d| d.get_temp::<LabsSetup>(id)).unwrap_or_else(labs_setup)
}

fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let t = Tokens::get(ui.ctx());
    let l = ui.label(RichText::new(tr(label)).size(theme::SMALL).color(t.text_dim));
    let r = ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(ui.available_width()).frame(widgets::text_field_frame(&t).inner_margin(theme::pad::ROW)));
    r.labelled_by(l.id).changed()
}

/// "From the Altair chat": the tasks and their phases, then what the person can set.
pub fn card(app: &mut CraftApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let Some(j) = job(&ctx) else { return };
    let t = Tokens::get(&ctx);
    let mut setup = edited(&ctx);
    let before = setup.clone();
    widgets::card(&t).inner_margin(theme::pad::ROOMY).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(theme::heading(j.name.clone(), theme::SECTION));
            widgets::pill(ui, &tr("From the Altair chat"), t.accent_ink, t.accent_soft);
            let (d, n) = progress(&j);
            if n > 0 {
                ui.label(RichText::new(format!("{d}/{n}")).size(theme::SMALL).color(t.text_dim));
            }
        });
        for (id, text) in &j.working {
            ui.label(RichText::new(format!("{} · {}", bot_name(&ctx, id), text)).size(theme::SMALL).color(t.text_dim));
        }
        ui.add_space(theme::space::MD);
        for task in &j.tasks {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&task.title).font(theme::semibold(theme::BODY)));
                ui.label(RichText::new(bot_name(&ctx, &task.bot)).size(theme::SMALL).color(t.text_faint));
                if task.shipped {
                    widgets::pill(ui, &tr("Shipped"), t.success, t.accent_soft);
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (i, p) in task.phases.iter().enumerate() {
                    let (fg, mark) = if i < task.done { (t.success, "✓ ") } else if i == task.done { (t.accent_ink, "▶ ") } else { (t.text_faint, "") };
                    ui.label(RichText::new(format!("{mark}{p}")).size(theme::SMALL).color(fg));
                    if i + 1 < task.phases.len() {
                        ui.label(RichText::new("›").size(theme::SMALL).color(t.text_faint));
                    }
                }
            });
            let mut skip = setup.skip.contains(&task.id);
            if widgets::toggle(ui, &mut skip, &tr("Leave this task alone")).clicked() {
                setup.skip.retain(|s| s != &task.id);
                if skip {
                    setup.skip.push(task.id.clone());
                }
            }
            ui.add_space(theme::space::SM);
        }
        if !j.steps.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (title, status) in &j.steps {
                    let fg = match status.as_str() {
                        "done" => t.success,
                        "doing" => t.accent_ink,
                        _ => t.text_faint,
                    };
                    ui.label(RichText::new(title).size(theme::SMALL).color(fg));
                }
            });
        }
        ui.add_space(theme::space::MD);
        ui.label(theme::heading(tr("Your setup for the team"), theme::BODY));
        ui.add_space(theme::space::SM);
        field(ui, "Goal", &mut setup.goal, "What should the team reach?");
        ui.add_space(theme::space::SM);
        field(ui, "Target", &mut setup.target, "A web address, or a file or folder");
        ui.add_space(theme::space::SM);
        let mode = usize::from(setup.mode == "deep");
        if let Some(i) = widgets::segmented(ui, &["Clean room", "Deep"], mode, theme::ControlSize::Medium) {
            setup.mode = if i == 1 { "deep" } else { "clean" }.into();
        }
        ui.add_space(theme::space::SM);
        widgets::toggle(ui, &mut setup.paused, &tr("Pause the team"));
        ui.label(RichText::new(tr("The team reads this before each turn. It takes effect on the next turn, not the one already running.")).size(theme::SMALL).color(t.text_faint));
    });
    if setup != before {
        write_labs_setup(&setup);
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("labs-setup-draft"), setup));
    }
    let _ = app;
}
