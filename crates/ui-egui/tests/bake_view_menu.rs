//! The Window ▸ Views bake entry through the real menu path: `ui.view.bakeMaps` switches to
//! Baking and shows the requested panel.
//!
//! This lives in its own test binary rather than `docking.rs`'s unit tests because a third
//! in-process eframe harness crashes this platform's headless teardown; one harness here runs in a
//! fresh process. The pure mode/panel policy is unit-tested in `docking::tests`.

use texturecraft_ui_egui::docking::Panel;
use texturecraft_ui_egui::state::Mode;
use texturecraft_ui_egui::{TextureCraftApp, menus};

#[test]
fn the_bake_view_menu_entry_switches_to_baking_and_shows_the_panel() {
    let session = texturecraft_engine::sample_session(128, 32).unwrap();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1600.0, 1200.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));
    harness.run_steps(3);
    // Start away from Baking, as a person clicking Window ▸ Views in Painting would.
    harness.state_mut().ui.mode = Mode::Painting;
    assert!(harness.state().session.project_open, "the sample opens a project");
    assert!(menus::enabled(harness.state(), "ui.view.bakeMaps"), "with a project the bake view is offered");

    let ctx = harness.ctx.clone();
    menus::invoke(harness.state_mut(), &ctx, "ui.view.bakeMaps");
    harness.run_steps(3);
    assert_eq!(harness.state().ui.mode, Mode::Baking, "the bake view switches to Baking");
    assert!(harness.state().ui.dock.is_visible(Panel::MeshMapSettings), "the requested bake panel is shown");
}
