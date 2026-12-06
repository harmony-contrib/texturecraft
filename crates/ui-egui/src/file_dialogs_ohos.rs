//! OpenHarmony delegates picking files to the embedding ability. Finish picker continuations as
//! cancelled so saves and unsaved-change prompts can be retried through the host.

use std::path::{Path, PathBuf};

pub(crate) use crate::file_dialog_bound::Bound;
pub(crate) use craft_host::PickRequest as FileRequest;

use crate::TextureCraftApp;
use crate::i18n::tr;

pub(crate) struct FileDialog;

impl FileDialog {
    pub fn open() -> FileRequest {
        FileRequest::open("open")
    }

    pub fn open_many() -> FileRequest {
        FileRequest::open_many("open")
    }

    pub fn save() -> FileRequest {
        FileRequest::save("save")
    }

    pub fn folder() -> FileRequest {
        FileRequest::folder("folder")
    }
}

pub struct FileDialogs;

impl FileDialogs {
    pub(crate) fn show_folder(&self, _path: &Path) -> std::io::Result<()> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, tr("Use the host app to open this folder.")))
    }
}

impl TextureCraftApp {
    pub(crate) fn ask_file(&mut self, _request: FileRequest, _bound: Bound, then: impl FnOnce(&mut Self, Vec<PathBuf>) + 'static) -> bool {
        then(self, Vec::new());
        self.toast(tr("Use the host app to choose a file."), false);
        false
    }
}
