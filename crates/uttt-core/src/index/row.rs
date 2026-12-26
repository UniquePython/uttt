#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    One,
    Two,
    Three,
}

impl Row {
    pub const MAX: Self = Self::Three;
}

impl Row {
    pub const fn value(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
        }
    }

    pub const fn index(self) -> usize {
        self.value() - 1
    }
}

impl TryFrom<usize> for Row {
    type Error = usize;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::One),
            2 => Ok(Self::Two),
            3 => Ok(Self::Three),
            _ => Err(value),
        }
    }
}
