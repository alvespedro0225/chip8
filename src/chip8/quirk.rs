use std::{collections::HashSet, ops::Deref};

use crate::ConvertError;

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Quirk {
    SetY = 1,
    IncrementI = 1 << 1,
    Nnx = 1 << 2,
    VfReset = 1 << 3,
}

impl TryFrom<String> for Quirk {
    type Error = ConvertError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "sety" => Ok(Quirk::SetY),
            "incrementi" => Ok(Quirk::IncrementI),
            "nnx" => Ok(Quirk::Nnx),
            "vfreset" => Ok(Quirk::VfReset),
            _ => Err(ConvertError::InvalidConvertion("Quirk".into(), value)),
        }
    }
}

#[derive(Debug)]
pub struct Quirks {
    inner: HashSet<Quirk>,
}

impl Quirks {
    pub fn new(flags: u8) -> Self {
        let mut inner = HashSet::new();
        let quirks = [Quirk::SetY, Quirk::IncrementI, Quirk::Nnx, Quirk::VfReset];
        for quirk in quirks {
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
        inner.insert(Quirk::IncrementI);
        inner.insert(Quirk::SetY);
        Self { inner }
    }
}

impl Deref for Quirks {
    type Target = HashSet<Quirk>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
