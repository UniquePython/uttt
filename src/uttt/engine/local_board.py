from dataclasses import dataclass

from uttt.engine.grid import Grid
from uttt.engine.player import Player

type LocalCell = Player | None


@dataclass(frozen=True)
class LocalBoard(Grid[LocalCell]):
    pass
