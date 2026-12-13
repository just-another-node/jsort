use crate::Direction;
use std::cmp::Ordering;

pub struct Cycle<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Cycle<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        T: Clone,
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len();
        if length < 2 {
            return;
        }

        let mut cycle_start = 0;

        while cycle_start < length - 1 {
            let mut item = self.values[cycle_start].clone();
            let mut position = cycle_start;
            let mut index = cycle_start + 1;
            while index < length {
                if compare(&self.values[index], &item) == Ordering::Less {
                    position += 1;
                }
                index += 1;
            }

            if position == cycle_start {
                cycle_start += 1;
                continue;
            }

            while position < length && compare(&item, &self.values[position]) == Ordering::Equal {
                position += 1;
            }

            if position < length {
                std::mem::swap(&mut item, &mut self.values[position]);
            }

            while position != cycle_start {
                position = cycle_start;
                let mut index = cycle_start + 1;
                while index < length {
                    if compare(&self.values[index], &item) == Ordering::Less {
                        position += 1;
                    }
                    index += 1;
                }

                while position < length && compare(&item, &self.values[position]) == Ordering::Equal
                {
                    position += 1;
                }

                if position < length {
                    std::mem::swap(&mut item, &mut self.values[position]);
                }
            }
            cycle_start += 1;
        }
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
