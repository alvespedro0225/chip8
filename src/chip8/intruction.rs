#[allow(clippy::upper_case_acronyms)]
#[derive(Debug)]
pub enum Instruction {
    I00E0,
    I1NNN(u16),
    I6XNN(usize, u8),
    I7XNN(usize, u8),
    IANNN(u16),
    IDXYN(usize, usize, u8),
}

impl Instruction {
    #[inline]
    pub fn should_render(&self) -> bool {
        matches!(self, Instruction::IDXYN(_, _, _))
    }
}
