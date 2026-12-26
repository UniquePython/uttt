from dataclasses import dataclass

from uttt.engine.grid import Grid
from uttt.engine.local_board import LocalBoard


@dataclass(frozen=True)
class MetaBoard(Grid[LocalBoard]):
    pass
