pub mod col;
pub mod error;
pub mod row;

use col::Col;
use error::Error;
use row::Row;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Idx {
    row: Row,
    col: Col,
}

impl Idx {
    pub const fn new(row: Row, col: Col) -> Self {
        Self { row, col }
    }

    pub const fn row(self) -> Row {
        self.row
    }

    pub const fn col(self) -> Col {
        self.col
    }
}

impl<R, C> TryFrom<(R, C)> for Idx
where
    Row: TryFrom<R, Error = usize>,
    Col: TryFrom<C, Error = usize>,
{
    type Error = Error;

    fn try_from((row, col): (R, C)) -> Result<Self, Self::Error> {
        let row = Row::try_from(row).map_err(Error::Row)?;
        let col = Col::try_from(col).map_err(Error::Col)?;

        Ok(Self::new(row, col))
    }
}
