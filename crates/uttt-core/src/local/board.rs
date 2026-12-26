use crate::grid::Grid;
use crate::player::Player;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LocalBoard(Grid<Option<Player>>);
