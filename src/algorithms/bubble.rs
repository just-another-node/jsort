use crate::Direction;
use std::cmp::Ordering;

pub struct Bubble<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Bubble<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        for end in (1..self.values.len()).rev() {
            let mut swapped = false;
            for i in 0..end {
                if compare(&self.values[i], &self.values[i + 1]) == Ordering::Greater {
                    self.values.swap(i, i + 1);
                    swapped = true;
                }
            }

            if !swapped {
                break;
            }
        }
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
