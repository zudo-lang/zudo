#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    // que me dice byte offset
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub const fn new() -> Self {
        Self {
            offset: 0,
            line: 1,
            column: 1,
        }
    }
}

impl Default for Position {
    fn default() -> Self {
        Self::new()
    }
}
