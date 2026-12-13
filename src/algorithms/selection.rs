use crate::Direction;
use std::cmp::Ordering;

pub struct Selection<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Selection<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn stable_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len();
        if length <= 1 {
            return;
        }

        for i in 0..length {
            let mut selected = i;
            for s in (i + 1)..length {
                if compare(&self.values[s], &self.values[selected]) == Ordering::Less {
                    selected = s;
                }
            }
            if selected != i {
                self.values[i..=selected].rotate_right(1);
            }
        }
    }

    pub fn stable(self, direction: Direction)
    where
        T: Ord,
    {
        self.stable_by(|a, b| match direction {
            Direction::Ascending => a.cmp(b),
            Direction::Descending => b.cmp(a),
        });
    }

    pub fn stable_by_key<K, F>(self, mut key: F, direction: Direction)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.stable_by(|a, b| {
            let order = key(a).cmp(&key(b));
            match direction {
                Direction::Ascending => order,
                Direction::Descending => order.reverse(),
            }
        });
    }

    pub fn unstable_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len();
        if length <= 1 {
            return;
        }

        for i in 0..length {
            let mut selected = i;

            for s in (i + 1)..length {
                if compare(&self.values[s], &self.values[selected]) == Ordering::Less {
                    selected = s;
                }
            }

            if selected != i {
                self.values.swap(i, selected);
            }
        }
    }

    pub fn unstable(self, direction: Direction)
    where
        T: Ord,
    {
        self.unstable_by(|a, b| match direction {
            Direction::Ascending => a.cmp(b),
            Direction::Descending => b.cmp(a),
        });
    }

    pub fn unstable_by_key<K, F>(self, mut key: F, direction: Direction)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.unstable_by(|a, b| {
            let order = key(a).cmp(&key(b));

            match direction {
                Direction::Ascending => order,
                Direction::Descending => order.reverse(),
            }
        });
    }
}
