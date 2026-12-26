#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    One,
    Two,
    Three,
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
