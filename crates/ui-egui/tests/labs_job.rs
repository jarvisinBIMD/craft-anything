//! The Labs job from the Altair chat: shown on Home and in the sidebar, and what the person
//! sets there is written for Altair. One test, so the environment it sets is its own.

use craft_anything_engine::Mode;
use craft_anything_ui_egui::demo;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

#[test]
fn the_altair_job_shows_and_the_setup_is_written() {
    let dir = std::env::temp_dir().join(format!("orochi-job-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (job, setup) = (dir.join("labs-job.json"), dir.join("labs-setup.json"));
    std::fs::write(
        &job,
        r#"{"name":"Konoha Office","features":[{"id":"f1","title":"Recreate the 3D game","bot":"kidomaru","phases":["Study","Build","Check"],"done":1,"criteria":"runs"}],"steps":[{"title":"Plan","status":"done","bots":[]}],"working":[{"id":"kabuto","text":"reading"}]}"#,
    )
    .unwrap();
    craft_anything_engine::settings::use_altair_dir(dir.clone());
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 900.0)).with_max_steps(32).build_eframe(|cc| {
        craft_anything_ui_egui::CraftApp::setup_context(&cc.egui_ctx);
        demo::app(demo::engine(Mode::Beginner, true))
    });
    h.run_steps(4);
    h.get_by_label("From the Altair chat");
    h.get_by_label("Recreate the 3D game");
    h.get_by_label_contains("▶ Build");
    assert!(h.query_all_by_label_contains("Konoha Office").count() >= 2, "the sidebar lists the job too");
    h.get_by_label("Pause the team").click();
    h.run_steps(3);
    let written = std::fs::read_to_string(&setup).expect("the setup was written");
    assert!(written.contains("\"paused\":true"), "{written}");
    // The window tells Altair what it shows, once it is told to.
    h.state_mut().publish_live();
    h.run_steps(3);
    let live = std::fs::read_to_string(dir.join("labs-live.json")).expect("the live state was written");
    assert!(live.contains("\"projects\"") && live.contains("\"at\""), "{live}");
    let _ = std::fs::remove_dir_all(&dir);
}
