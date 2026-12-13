use crate::Direction;
use crate::algorithms::{heap::heap, insertion::insertion};
use std::cmp::Ordering;

pub struct Introsort<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Introsort<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        T: Clone,
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len();
        if length <= 1 {
            return;
        }
        let depth_limit = 2 * (usize::BITS - 1 - length.leading_zeros()) as usize;
        introsort_util(self.values, 0, self.values.len(), depth_limit, &mut compare);
    }

    pub fn sort(self, direction: Direction)
    where
        T: Ord + Clone,
    {
        self.sort_by(|a, b| match direction {
            Direction::Ascending => a.cmp(b),
            Direction::Descending => b.cmp(a),
        });
    }

    pub fn sort_by_key<K, F>(self, mut key: F, direction: Direction)
    where
        T: Clone,
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.sort_by(|a, b| match direction {
            Direction::Ascending => key(a).cmp(&key(b)),
            Direction::Descending => key(b).cmp(&key(a)),
        });
    }
}

fn partition<T, F>(values: &mut [T], low: usize, high: usize, compare: &mut F) -> usize
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let pivot = values[high - 1].clone();
    let mut i = low;

    for j in low..high - 1 {
        if compare(&values[j], &pivot) != Ordering::Greater {
            values.swap(i, j);
            i += 1;
        }
    }

    values.swap(i, high - 1);
    i
}

fn median_of_three<T, F>(values: &[T], a: usize, b: usize, c: usize, compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    if compare(&values[a], &values[b]) == Ordering::Less {
        if compare(&values[b], &values[c]) == Ordering::Less {
            b
        } else if compare(&values[a], &values[c]) == Ordering::Less {
            c
        } else {
            a
        }
    } else if compare(&values[a], &values[c]) == Ordering::Less {
        a
    } else if compare(&values[b], &values[c]) == Ordering::Less {
        c
    } else {
        b
    }
}

fn introsort_util<T, F>(
    values: &mut [T],
    begin: usize,
    end: usize,
    depth_limit: usize,
    compare: &mut F,
) where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let size = end - begin;
    if size <= 1 {
        return;
    }

    if size < 16 {
        insertion(values, compare);
        return;
    }

    if depth_limit == 0 {
        heap(values, compare);
        return;
    }

    let pivot = median_of_three(values, begin, begin + size / 2, end - 1, compare);
    values.swap(pivot, end - 1);

    let partition_point = partition(values, begin, end, compare);
    introsort_util(values, begin, partition_point, depth_limit - 1, compare);

    introsort_util(values, partition_point + 1, end, depth_limit - 1, compare);
    return;
}
