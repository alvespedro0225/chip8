#[allow(clippy::upper_case_acronyms)]
pub(crate) enum Instruction {
    I00E0,
    I1NNN(u16),
    I6XNN(usize, u8),
    I7XNN(usize, u8),
    IANNN(u16),
    IDXYN(usize, usize, u8),
}
