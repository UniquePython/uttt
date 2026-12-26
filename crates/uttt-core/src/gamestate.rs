use crate::index::Idx;
use crate::index::col::Col;
use crate::index::row::Row;
use crate::meta::MetaBoard;
use crate::player::Player;
use crate::status::BoardStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameState {
    board: MetaBoard,
    turn: Player,
    last_cell: Option<Idx>,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            board: MetaBoard::default(),
            turn: Player::X,
            last_cell: None,
        }
    }

    pub fn legal_boards(self) -> Vec<Idx> {
        match self.last_cell {
            Some(cell) if self.board[cell].status() == BoardStatus::InProgress => vec![cell],
            _ => Idx::ALL
                .into_iter()
                .filter(|&idx| self.board[idx].status() == BoardStatus::InProgress)
                .collect(),
        }
    }
}
