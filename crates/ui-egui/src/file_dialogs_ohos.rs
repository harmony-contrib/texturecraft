//! OpenHarmony non-blocking file dialogs delegated to `Services::file_dialog`.
//!
//! When the embedding ability supplies `Services::file_dialog`, requests are dispatched without
//! blocking the UI thread and their continuations run on a later frame in
//! [`TextureCraftApp::run_file_dialog_answers`]. When no service is installed, continuations finish
//! as cancelled so saves and unsaved-change prompts stay recoverable.

use std::path::{Path, PathBuf};
use std::sync::mpsc;

pub(crate) use crate::file_dialog_bound::Bound;
pub(crate) use craft_host::PickRequest as FileRequest;

use crate::i18n::{tr, trf};
use crate::{FileDialogAnswer, FileDialogFilter, FileDialogKind, FileDialogRequest, TextureCraftApp};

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

type Then = Box<dyn FnOnce(&mut TextureCraftApp, Vec<PathBuf>)>;

struct PendingDialog {
    rx: mpsc::Receiver<FileDialogAnswer>,
    project: Option<u64>,
    settings: Option<u64>,
    then: Then,
}

#[derive(Default)]
pub struct FileDialogs {
    pending: Vec<PendingDialog>,
}

impl FileDialogs {
    pub(crate) fn show_folder(&self, _path: &Path) -> std::io::Result<()> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, tr("Use the host app to open this folder.")))
    }

    /// Requests that have not been answered yet.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

fn to_dialog_request(request: FileRequest) -> FileDialogRequest {
    let kind = match request.kind {
        craft_host::PickKind::Open => FileDialogKind::Open,
        craft_host::PickKind::OpenMany => FileDialogKind::OpenMany,
        craft_host::PickKind::Save => FileDialogKind::Save,
        craft_host::PickKind::Folder => FileDialogKind::Folder,
    };
    let filters = request.filters.into_iter().map(|filter| FileDialogFilter { name: filter.name, extensions: filter.extensions }).collect();
    FileDialogRequest { kind, title: request.title, filters, directory: request.directory.or(request.default_directory), file_name: request.file_name }
}

impl TextureCraftApp {
    pub(crate) fn ask_file(&mut self, request: FileRequest, bound: Bound, then: impl FnOnce(&mut Self, Vec<PathBuf>) + 'static) -> bool {
        let Some(handler) = self.services.file_dialog.as_ref() else {
            then(self, Vec::new());
            self.toast(tr("Use the host app to choose a file."), false);
            return false;
        };
        if !self.file_dialogs.pending.is_empty() {
            return false;
        }
        let project = (bound == Bound::Project).then_some(self.session.project_id);
        let settings = match bound {
            Bound::Settings(id) => Some(id),
            _ => None,
        };
        let rx = handler(to_dialog_request(request));
        self.file_dialogs.pending.push(PendingDialog { rx, project, settings, then: Box::new(then) });
        true
    }

    /// Runs the continuations of any host file dialogs that have completed.
    pub(crate) fn run_file_dialog_answers(&mut self) {
        if self.file_dialogs.pending.is_empty() {
            return;
        }
        let pending = std::mem::take(&mut self.file_dialogs.pending);
        let mut ready = Vec::new();
        for item in pending {
            match item.rx.try_recv() {
                Ok(answer) => ready.push((item.project, item.settings, item.then, answer)),
                Err(mpsc::TryRecvError::Empty) => self.file_dialogs.pending.push(item),
                Err(mpsc::TryRecvError::Disconnected) => ready.push((item.project, item.settings, item.then, Ok(Vec::new()))),
            }
        }
        for (project, settings, then, answer) in ready {
            if settings.is_some_and(|id| !app_settings_is_current(self, id)) {
                continue;
            }
            let paths = match answer {
                Ok(paths) => paths,
                Err(why) => {
                    self.toast(trf("The file dialog couldn't be shown: {error}", &[("error", &why)]), true);
                    Vec::new()
                }
            };
            let moved_on = project.is_some_and(|id| id != self.session.project_id);
            if moved_on && !paths.is_empty() {
                self.toast(tr("The project changed while the dialog was open, so nothing was done"), true);
            }
            then(self, if moved_on { Vec::new() } else { paths });
        }
    }
}

fn app_settings_is_current(app: &TextureCraftApp, id: u64) -> bool {
    app.ui.windows.settings && app.ui.windows.settings_draft.as_ref().is_some_and(|draft| draft.id == id)
}
