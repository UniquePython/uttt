use std::ops::{Index, IndexMut};

use crate::grid::Grid;
use crate::index::Idx;
use crate::local::status::BoardStatus;
use crate::player::Player;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LocalBoard(Grid<Option<Player>>);

impl LocalBoard {
    pub fn status(self) -> BoardStatus {
        match self.0.check_lines(|cell| cell) {
            Some(player) => BoardStatus::Won(player),
            None => {
                if self.into_iter().all(|cell| cell.is_some()) {
                    BoardStatus::Drawn
                } else {
                    BoardStatus::InProgress
                }
            }
        }
    }
}

impl<I: Into<Idx>> Index<I> for LocalBoard {
    type Output = Option<Player>;

    fn index(&self, index: I) -> &Self::Output {
        &self.0[index]
    }
}

impl<I: Into<Idx>> IndexMut<I> for LocalBoard {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<'a> IntoIterator for &'a LocalBoard {
    type Item = &'a Option<Player>;
    type IntoIter = <&'a Grid<Option<Player>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (&self.0).into_iter()
    }
}

impl<'a> IntoIterator for &'a mut LocalBoard {
    type Item = &'a mut Option<Player>;
    type IntoIter = <&'a mut Grid<Option<Player>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (&mut self.0).into_iter()
    }
}

impl IntoIterator for LocalBoard {
    type Item = Option<Player>;
    type IntoIter = <Grid<Option<Player>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
