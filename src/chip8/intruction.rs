#[allow(clippy::upper_case_acronyms)]
#[derive(Debug)]
pub enum Instruction {
    I00E0,
    I00EE,
    I1NNN(usize),
    I2NNN(usize),
    I3XNN(usize, u8),
    I4XNN(usize, u8),
    I5XY0(usize, usize),
    I6XNN(usize, u8),
    I7XNN(usize, u8),
    I8XY0(usize, usize),
    I8XY1(usize, usize),
    I8XY2(usize, usize),
    I8XY3(usize, usize),
    I8XY4(usize, usize),
    I8XY5(usize, usize),
    I8XY6(usize, usize),
    I8XY7(usize, usize),
    I8XYE(usize, usize),
    I9XY0(usize, usize),
    IANNN(usize),
    IDXYN(usize, usize, u8),
    IFX1E(usize),
    IFX33(usize),
    IFX55(usize),
    IFX65(usize),
}

impl Instruction {
    #[inline]
    pub fn should_render(&self) -> bool {
        matches!(self, Instruction::IDXYN(_, _, _))
    }
}
