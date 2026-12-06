/// The state the answer still needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    /// The continuation reads or changes the open project, and does not run on another one.
    Project,
    /// The continuation does not depend on the open project.
    App,
    /// The Settings draft that asked for a folder.
    Settings(u64),
}
