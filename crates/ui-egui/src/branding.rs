//! Host identity, independent of engine names and the .tcraft project format.

/// A separately distributed host's name, PNG icon and attribution.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

impl Branding {
    pub(crate) fn icon_key(self) -> egui::Id {
        egui::Id::unique(("texturecraft-host-brand", self.icon_png.as_ptr(), self.icon_png.len()))
    }
}

/// Optional services supplied by an embedding host after creating the app.
#[derive(Default)]
pub struct Services {
    /// `None` preserves TextureCraft's identity. Disable `upstream-branding` to omit its artwork.
    pub branding: Option<Branding>,
}

#[cfg(feature = "upstream-branding")]
pub(crate) const UPSTREAM_ICON: Option<&[u8]> = Some(include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.texturecraft.png"));
#[cfg(not(feature = "upstream-branding"))]
pub(crate) const UPSTREAM_ICON: Option<&[u8]> = None;
