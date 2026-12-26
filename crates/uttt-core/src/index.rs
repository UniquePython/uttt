pub mod col;
pub mod row;

use col::Col;
use row::Row;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Index {
    row: Row,
    col: Col,
}

impl Index {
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

impl From<(Row, Col)> for Index {
    fn from((row, col): (Row, Col)) -> Self {
        Self::new(row, col)
    }
}
