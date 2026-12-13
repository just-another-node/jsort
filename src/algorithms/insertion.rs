use crate::Direction;
use std::cmp::Ordering;

pub struct Insertion<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Insertion<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        insertion(self.values, &mut compare);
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

pub fn insertion<T, F>(values: &mut [T], compare: &mut F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 && compare(&values[j], &values[j - 1]) == Ordering::Less {
            values.swap(j, j - 1);
            j -= 1;
        }
    }
}
