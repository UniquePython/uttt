use std::fmt;
use std::ops::{Index, IndexMut};

use crate::index::Idx;
use crate::index::col::Col;
use crate::index::row::Row;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid<T: Default + Copy> {
    data: [[T; Col::MAX.value()]; Row::MAX.value()],
}

impl<T: Default + Copy> Grid<T> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T: Default + Copy> Default for Grid<T> {
    fn default() -> Self {
        Self {
            data: [[T::default(); Col::MAX.value()]; Row::MAX.value()],
        }
    }
}

impl<T: Default + Copy> From<[[T; Col::MAX.value()]; Row::MAX.value()]> for Grid<T> {
    fn from(data: [[T; Col::MAX.value()]; Row::MAX.value()]) -> Self {
        Self { data }
    }
}

impl<I, T: Default + Copy> Index<I> for Grid<T>
where
    Idx: TryFrom<I>,
    <Idx as TryFrom<I>>::Error: fmt::Debug,
{
    type Output = T;

    fn index(&self, index: I) -> &Self::Output {
        let index = Idx::try_from(index).expect("index out of bounds");
        &self.data[index.row().index()][index.col().index()]
    }
}

impl<I, T: Default + Copy> IndexMut<I> for Grid<T>
where
    Idx: TryFrom<I>,
    <Idx as TryFrom<I>>::Error: fmt::Debug,
{
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        let index = Idx::try_from(index).expect("index out of bounds");
        &mut self.data[index.row().index()][index.col().index()]
    }
}

impl<'a, T: Default + Copy> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Flatten<std::slice::Iter<'a, [T; Col::MAX.value()]>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter().flatten()
    }
}

impl<'a, T: Default + Copy> IntoIterator for &'a mut Grid<T> {
    type Item = &'a mut T;
    type IntoIter = std::iter::Flatten<std::slice::IterMut<'a, [T; Col::MAX.value()]>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter_mut().flatten()
    }
}

impl<T: Default + Copy> IntoIterator for Grid<T> {
    type Item = T;
    type IntoIter =
        std::iter::Flatten<std::array::IntoIter<[T; Col::MAX.value()], { Row::MAX.value() }>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter().flatten()
    }
}
