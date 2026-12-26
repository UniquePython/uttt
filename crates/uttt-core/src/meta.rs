use std::ops::{Index, IndexMut};

use crate::grid::Grid;
use crate::index::Idx;
use crate::local::LocalBoard;
use crate::status::BoardStatus;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MetaBoard(Grid<LocalBoard>);

impl MetaBoard {
    pub fn status(self) -> BoardStatus {
        match self
            .0
            .check_lines(|local_board| match local_board.status() {
                BoardStatus::Won(player) => Some(player),
                _ => None,
            }) {
            Some(player) => BoardStatus::Won(player),
            None => {
                if self
                    .into_iter()
                    .all(|local_board| local_board.status() != BoardStatus::InProgress)
                {
                    BoardStatus::Drawn
                } else {
                    BoardStatus::InProgress
                }
            }
        }
    }
}

impl<I: Into<Idx>> Index<I> for MetaBoard {
    type Output = LocalBoard;

    fn index(&self, index: I) -> &Self::Output {
        &self.0[index]
    }
}

impl<I: Into<Idx>> IndexMut<I> for MetaBoard {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<'a> IntoIterator for &'a MetaBoard {
    type Item = &'a LocalBoard;
    type IntoIter = <&'a Grid<LocalBoard> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (&self.0).into_iter()
    }
}

impl<'a> IntoIterator for &'a mut MetaBoard {
    type Item = &'a mut LocalBoard;
    type IntoIter = <&'a mut Grid<LocalBoard> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (&mut self.0).into_iter()
    }
}

impl IntoIterator for MetaBoard {
    type Item = LocalBoard;
    type IntoIter = <Grid<LocalBoard> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
