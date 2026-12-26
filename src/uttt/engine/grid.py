from collections.abc import Iterator
from dataclasses import dataclass
from typing import overload

from uttt.engine.index import BoardIndex, RowOrCol

type GridRow[T] = tuple[T, T, T]
type GridData[T] = tuple[GridRow[T], GridRow[T], GridRow[T]]


@dataclass(frozen=True)
class Grid[T]:
    data: GridData[T]

    def __iter__(self) -> Iterator[GridRow[T]]:
        return iter(self.data)

    @overload
    def __getitem__(self, index: RowOrCol) -> GridRow[T]: ...

    @overload
    def __getitem__(self, index: BoardIndex) -> T: ...

    def __getitem__(self, index: RowOrCol | BoardIndex) -> GridRow[T] | T:
        if isinstance(index, tuple):
            row, col = index
            return self.data[row][col]

        return self.data[index]

    def __len__(self) -> int:
        return len(self.data)

    def cells(self) -> Iterator[T]:
        for row in self.data:
            yield from row
