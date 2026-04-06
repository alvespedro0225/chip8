use std::{collections::HashSet, ops::Deref};

const QUIRKS: [Quirk; 4] = [
    Quirk::SetYOnShift,
    Quirk::IncrementIOnMemory,
    Quirk::Nnx,
    Quirk::VfReset,
];

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Quirk {
    SetYOnShift = 1,
    IncrementIOnMemory = 1 << 1,
    Nnx = 1 << 2,
    VfReset = 1 << 3,
}

#[derive(Debug)]
pub struct Quirks {
    inner: HashSet<Quirk>,
}

impl Quirks {
    pub fn new(flags: u8) -> Self {
        let mut inner = HashSet::new();

        for &quirk in &QUIRKS {
            if flags & quirk as u8 > 0 {
                inner.insert(quirk);
            }
        }

        Self { inner }
    }
}

impl Default for Quirks {
    fn default() -> Self {
        let mut inner = HashSet::new();
        inner.insert(Quirk::VfReset);
        inner.insert(Quirk::IncrementIOnMemory);
        inner.insert(Quirk::SetYOnShift);
        Self { inner }
    }
}

impl Deref for Quirks {
    type Target = HashSet<Quirk>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
