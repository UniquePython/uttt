use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Row(usize),
    Col(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Row(row) => write!(f, "row {row} is out of bounds"),
            Self::Col(col) => write!(f, "col {col} is out of bounds"),
        }
    }
}

impl std::error::Error for Error {}
