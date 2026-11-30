pub const CODE_LENGTH: usize = 10;

#[derive(Clone, Default)]
pub struct SceneStateCodeEntry {
    pub clock_musec: u64,

    pub code: [char; CODE_LENGTH],
    pub cursor_pos: usize,
    pub cursor_start_musec: u64,

    pub code_entered_musec: Option<u64>,
    pub code_ok: bool,
}
