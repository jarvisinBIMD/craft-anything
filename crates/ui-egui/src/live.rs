//! Tells Altair what this window shows (`labs-live.json`): the projects, which run, which ask,
//! which is open. The Labs bots there work through another process, so without this they can't
//! see the app the person is looking at. Written when something changed, and every few seconds
//! so Altair can tell the window is open.

use crate::CraftApp;
use crate::state::Screen;
use craft_anything_engine::settings::write_labs_live;
use serde_json::json;

const BEAT: f64 = 5.0;

pub fn publish(app: &CraftApp, ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    let key = egui::Id::new("labs-live-last");
    let (last_at, last): (f64, String) = ctx.data(|d| d.get_temp(key)).unwrap_or((-BEAT, String::new()));
    ctx.request_repaint_after(std::time::Duration::from_secs_f64(BEAT));
    if now - last_at < 1.0 {
        return;
    }
    let open = app.workspace.as_ref().map(|w| w.root.clone());
    let projects: Vec<_> = app
        .projects
        .iter()
        .map(|w| {
            let m = &w.manifest;
            json!({
                "name": m.name,
                "folder": w.root.display().to_string(),
                "status": format!("{:?}", m.status),
                "note": m.note.chars().take(200).collect::<String>(),
                "request": m.request.chars().take(200).collect::<String>(),
                "running": app.runs.position(&w.root).is_some(),
                "asking": app.asking.contains(&w.root),
                "open": open.as_ref() == Some(&w.root),
            })
        })
        .collect();
    let body = json!({
        "screen": format!("{:?}", app.state.screen),
        "deep": app.settings.deep_mode,
        "projects_dir": app.settings.projects_dir().display().to_string(),
        "projects": projects,
        "on_project_screen": app.state.screen == Screen::Project,
        // The open project's evidence folder: the CLI and MCP of the Labs bots default to it.
        "cli_project": app.workspace.as_ref().map(|w| w.investigation_dir().display().to_string()),
    });
    let text = body.to_string();
    // Changed: write now. Unchanged: write again only when the beat is due, so Altair sees it is alive.
    if text != last || now - last_at >= BEAT {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let mut stamped = body;
        stamped["at"] = json!(at as u64);
        write_labs_live(&stamped.to_string());
        ctx.data_mut(|d| d.insert_temp(key, (now, text)));
    }
}
