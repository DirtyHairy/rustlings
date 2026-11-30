#[derive(Clone)]
pub enum SceneCodeEntryState {
    Entry,
    Valid,
    Invalid,
}

#[derive(Clone)]
pub struct SceneStateCodeEntry {
    pub clock_musec: u64,

    pub state: SceneCodeEntryState,
    pub state_entered_musec: u64,
}
