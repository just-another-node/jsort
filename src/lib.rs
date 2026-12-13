mod algorithms;

pub use algorithms::quick::{Partition, Pivot};
pub use algorithms::{
    Bubble, Bucket, Counting, Cycle, Heap, Insertion, Introsort, Merge, Merge3, Pigeonhole, Quick,
    Radix, Selection, TimSort,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}

pub struct JSort<'a, T> {
    values: &'a mut [T],
}
impl<'a, T> JSort<'a, T>
where
    T: Clone + std::fmt::Debug,
{
    pub fn selection(self) -> Selection<'a, T> {
        Selection::new(self.values)
    }
    pub fn insertion(self) -> Insertion<'a, T> {
        Insertion::new(self.values)
    }
    pub fn bubble(self) -> Bubble<'a, T> {
        Bubble::new(self.values)
    }
    pub fn merge(self) -> Merge<'a, T> {
        Merge::new(self.values)
    }
    pub fn quick(self) -> Quick<'a, T> {
        Quick::new(self.values)
    }
    pub fn heap(self) -> Heap<'a, T> {
        Heap::new(self.values)
    }
    pub fn cycle(self) -> Cycle<'a, T> {
        Cycle::new(self.values)
    }
    pub fn merge_3_way(self) -> Merge3<'a, T> {
        Merge3::new(self.values)
    }
    pub fn counting(self) -> Counting<'a, T> {
        Counting::new(self.values)
    }
    pub fn radix(self) -> Radix<'a, T> {
        Radix::new(self.values)
    }
    pub fn bucket(self) -> Bucket<'a, T> {
        Bucket::new(self.values)
    }
    pub fn pigeonhole(self) -> Pigeonhole<'a, T> {
        Pigeonhole::new(self.values)
    }
    pub fn introsort(self) -> Introsort<'a, T> {
        Introsort::new(self.values)
    }
    pub fn timsort(self) -> TimSort<'a, T> {
        TimSort::new(self.values)
    }
}

pub trait JSortExt<T> {
    fn jsort(&mut self) -> JSort<'_, T>;
}
impl<T> JSortExt<T> for [T] {
    fn jsort(&mut self) -> JSort<'_, T> {
        JSort { values: self }
    }
}
