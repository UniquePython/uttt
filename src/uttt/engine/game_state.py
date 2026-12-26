from dataclasses import dataclass

from uttt.engine.index import BoardIndex
from uttt.engine.meta_board import MetaBoard
from uttt.engine.player import Player


@dataclass(frozen=True)
class GameState:
    board: MetaBoard
    turn: Player
    last_cell: BoardIndex | None
