//! Host identity, independent of engine names and the .tcraft project format.

use std::path::PathBuf;
use std::sync::mpsc;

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

/// What a host-provided non-blocking file dialog should pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDialogKind {
    Open,
    OpenMany,
    Save,
    Folder,
}

/// One file-type filter for a host-provided file dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Non-blocking file-dialog request handed to [`Services::file_dialog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogRequest {
    pub kind: FileDialogKind,
    pub title: Option<String>,
    pub filters: Vec<FileDialogFilter>,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
}

/// Asynchronous result of [`Services::file_dialog`]: `Ok(paths)` (empty = cancelled) or `Err(message)`.
pub type FileDialogAnswer = Result<Vec<PathBuf>, String>;

/// Non-blocking file-dialog handler supplied by an embedding host (e.g. OpenHarmony `FilesPlugin`).
pub type FileDialogFn = Box<dyn Fn(FileDialogRequest) -> mpsc::Receiver<FileDialogAnswer>>;

/// External URL opener supplied by an embedding host (e.g. OpenHarmony `UrlClient`).
pub type OpenUrlFn = Box<dyn Fn(&str) -> Result<(), String>>;

/// Optional services supplied by an embedding host after creating the app.
#[derive(Default)]
pub struct Services {
    /// `None` preserves TextureCraft's identity. Disable `upstream-branding` to omit its artwork.
    pub branding: Option<Branding>,
    /// Non-blocking file picker service polled on later frames without blocking the UI thread.
    pub file_dialog: Option<FileDialogFn>,
    /// External URL opener; when `None`, falls back to `egui::Context::open_url`.
    pub open_url: Option<OpenUrlFn>,
}

#[cfg(feature = "upstream-branding")]
pub(crate) const UPSTREAM_ICON: Option<&[u8]> = Some(include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.texturecraft.png"));
#[cfg(not(feature = "upstream-branding"))]
pub(crate) const UPSTREAM_ICON: Option<&[u8]> = None;
