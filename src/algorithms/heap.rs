use crate::Direction;
use std::cmp::Ordering;

pub struct Heap<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Heap<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len() as isize;
        if length < 1 {
            return;
        }
        heap(self.values, &mut compare);
    }

    pub fn sort(self, direction: Direction)
    where
        T: Ord,
    {
        self.sort_by(|a, b| match direction {
            Direction::Ascending => a.cmp(b),
            Direction::Descending => b.cmp(a),
        });
    }

    pub fn sort_by_key<K, F>(self, mut key: F, direction: Direction)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.sort_by(|a, b| match direction {
            Direction::Ascending => key(a).cmp(&key(b)),
            Direction::Descending => key(b).cmp(&key(a)),
        });
    }
}

pub fn heap<T, F>(values: &mut [T], mut compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let length = values.len();
    let mut index = length as isize / 2 - 1;
    while index >= 0 {
        check_child_nodes(values, length, index as usize, &mut compare);
        index -= 1;
    }

    index = length as isize - 1;
    while index != 0 {
        values.swap(0, index as usize);
        check_child_nodes(values, index as usize, 0, &mut compare);
        index -= 1;
    }
}

fn check_child_nodes<T, F>(values: &mut [T], n: usize, i: usize, compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let mut largest = i;
    let left_index = (2 * i) + 1;
    let right_index = (2 * i) + 2;

    if left_index < n && compare(&values[left_index], &values[largest]) == Ordering::Greater {
        largest = left_index;
    }
    if right_index < n && compare(&values[right_index], &values[largest]) == Ordering::Greater {
        largest = right_index;
    }

    if largest != i {
        values.swap(i, largest);
        check_child_nodes(values, n, largest, compare);
    }
}
