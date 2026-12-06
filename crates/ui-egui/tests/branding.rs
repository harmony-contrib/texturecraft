//! Embedding hosts can replace identity without changing engine or project-format names.

use egui::{ViewportCommand, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use texturecraft_ui_egui::{Branding, TextureCraftApp};

fn branding() -> Branding {
    // Original procedural test icon; no distribution artwork is bundled for this test.
    let image = image::RgbaImage::from_fn(32, 32, |x, y| image::Rgba([30, (120 + x * 3) as u8, (140 + y * 3) as u8, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).unwrap();
    Branding {
        name: "Embedded Editor",
        icon_png: Box::leak(png.into_inner().into_boxed_slice()),
        attribution: "Independent adaptation of TextureCraft. Upstream contributors retain their copyrights.",
    }
}

#[test]
fn host_identity_reaches_the_window_menu_and_about_dialog() {
    let session = texturecraft_engine::sample_session(256, 64).unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 960.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));
    assert_eq!(h.state().display_name(), "TextureCraft");
    let host = branding();
    let app = h.state_mut();
    app.services.branding = Some(host);
    app.ui.windows.start = app.ui.prefs.start_window;
    texturecraft_ui_egui::i18n::set_language("en");
    h.step();
    assert_eq!(h.state().display_name(), host.name);
    assert!(h.output().viewport_output.get(&ViewportId::ROOT).unwrap().commands.contains(&ViewportCommand::Title(host.name.into())));
    h.step();
    assert!(!h.output().viewport_output.get(&ViewportId::ROOT).unwrap().commands.contains(&ViewportCommand::Title(host.name.into())));
    h.get_by_label("Continue with the sample project").click();
    h.run_steps(3);
    assert!(!h.state().ui.windows.start);

    h.get_by_label("Help").click();
    h.run_steps(3);
    h.get_by_label("About Embedded Editor").click();
    h.run_steps(3);
    h.get_by_label(host.attribution);
    assert!(h.query_by_label("Made by the ArtCraft team and community.").is_none());
    assert!(h.query_by_label("Join the ArtCraft community on Discord").is_none());
}

#[test]
#[ignore = "requires a GPU adapter and TC_UI_SNAPSHOTS"]
fn host_branding_snapshot() {
    let Some(dir) = std::env::var_os("TC_UI_SNAPSHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let session = texturecraft_engine::sample_session(256, 64).unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 960.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .with_pixels_per_point(1.0)
        .wgpu()
        .build_eframe(|cc| {
            let mut app = TextureCraftApp::new(cc, session);
            app.services.branding = Some(branding());
            app.ui.windows.about = true;
            app
        });
    h.run_steps(6);
    h.render().unwrap().save(dir.join("host-branding.png")).unwrap();
}
