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
    pub const ALL: [Self; Row::MAX.value() * Col::MAX.value()] = [
        Idx::new(Row::One, Col::One),
        Idx::new(Row::One, Col::Two),
        Idx::new(Row::One, Col::Three),
        Idx::new(Row::Two, Col::One),
        Idx::new(Row::Two, Col::Two),
        Idx::new(Row::Two, Col::Three),
        Idx::new(Row::Three, Col::One),
        Idx::new(Row::Three, Col::Two),
        Idx::new(Row::Three, Col::Three),
    ];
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
