//! Render the real Settings page in both modes, three languages and three window sizes: every tab
//! shows its content, and no control or text runs past the window. Locale changes stay in one test
//! (the catalog is global).

use craft_anything_engine::Mode;
use craft_anything_ui_egui::state::SettingsTab;
use craft_anything_ui_egui::{CraftApp, demo, i18n, settings_ui, theme};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const TABS: [(SettingsTab, &str, &str); 7] = [
    (SettingsTab::General, "General", "Mode"),
    (SettingsTab::Engines, "Engines", "Clean room / Deep"),
    (SettingsTab::Ai, "AI", "Claude"),
    (SettingsTab::Builds, "Builds", "Good enough"),
    (SettingsTab::Plugins, "Plugins", "No plugins yet."),
    (SettingsTab::Safety, "Safety", "Ask before running anything"),
    (SettingsTab::About, "About", "Orochi Labs"),
];

fn harness(mode: Mode, size: egui::Vec2, zoom: f32, lang: &str) -> Harness<'static, CraftApp> {
    let mut app = demo::app(demo::engine(mode, true));
    app.settings.language = lang.into();
    app.settings.projects_dir = Some("/samples/projects with a deliberately long name for wrapping".into());
    app.state.settings_open = true;
    app.detected = Some(demo::detected());
    i18n::set_language(lang);
    let mut frames = 0;
    let mut h = Harness::builder().with_size(size).with_max_steps(64).build_ui_state(
        move |ui, app| {
            frames += 1;
            if frames == 1 {
                CraftApp::setup_context(ui.ctx());
                ui.ctx().set_zoom_factor(zoom);
            }
            // Font definitions bind at the start of a later pass: draw nothing until then.
            if frames < 3 {
                return;
            }
            theme::apply(ui.ctx(), app.theme_kind());
            settings_ui::screen(app, ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

#[test]
fn settings_page_fits_and_remains_usable_in_each_viewport_and_language() {
    for mode in [Mode::Beginner, Mode::Experienced] {
        let mut failures = Vec::new();
        for lang in ["en", "tr", "de"] {
            for (name, size, zoom) in [("small-2x", egui::vec2(760.0, 520.0), 2.0), ("normal", egui::vec2(900.0, 600.0), 1.0), ("desktop", egui::vec2(1440.0, 900.0), 1.0)] {
                let mut h = harness(mode, size, zoom, lang);
                let viewport = h.ctx.content_rect();
                for (tab, label, content) in TABS {
                    h.state_mut().state.settings_tab = tab;
                    h.run_steps(4);
                    h.get_by_label(&i18n::tr(content));
                    // The tab is reachable on screen (a scrolling strip may hold it off to the side).
                    let selected = h.get_by_label(&i18n::tr(label)).rect();
                    if selected.top() < viewport.top() - 0.5 || selected.bottom() > viewport.bottom() + 0.5 {
                        failures.push(format!("{lang}/{name}/{label}: tab {selected:?} is outside {viewport:?} vertically"));
                    }
                    // Controls stay inside the window sideways.
                    for role in [egui::accesskit::Role::Button, egui::accesskit::Role::CheckBox, egui::accesskit::Role::TextInput, egui::accesskit::Role::ComboBox] {
                        for node in h.query_all_by_role(role) {
                            let rect = node.rect();
                            if TABS.iter().any(|(_, title, _)| h.query_all_by_label(&i18n::tr(title)).any(|tab| tab.rect() == rect)) {
                                continue;
                            }
                            if rect.left() < viewport.left() - 0.5 || rect.right() > viewport.right() + 0.5 {
                                failures.push(format!("{lang}/{name}/{label}: {role:?} {rect:?} leaves the window sideways"));
                            }
                        }
                    }
                    // Painted text too, including wrapped translated blurbs.
                    for shape in &h.output().shapes {
                        if let egui::Shape::Text(text) = &shape.shape {
                            if TABS.iter().any(|(_, title, _)| i18n::tr(title) == text.galley.text()) {
                                continue;
                            }
                            let rect = text.galley.rect.translate(text.pos.to_vec2());
                            if rect.right() > viewport.right() + 0.5 {
                                failures.push(format!("{lang}/{name}/{label}: text {:?} runs past the window", text.galley.text().chars().take(30).collect::<String>()));
                            }
                        }
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{mode:?}: {} problems:\n{}", failures.len(), failures.join("\n"));
    }
    i18n::set_language("en");
}
