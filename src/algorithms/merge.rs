use crate::Direction;
use std::cmp::Ordering;

pub struct Merge<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Merge<'a, T>
where
    T: Clone,
{
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        merge(self.values, &mut compare);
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

pub fn merge<'a, T, F>(values: &'a mut [T], compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    if values.len() > 1 {
        let midpoint = values.len() / 2;
        let (a, b) = values.split_at_mut(midpoint);
        merge(a, compare);
        merge(b, compare);

        let mut result: Vec<T> = Vec::new();
        let mut a_count = 0;
        let mut b_count = 0;

        while a_count < a.len() && b_count < b.len() {
            match compare(&a[a_count], &b[b_count]) {
                Ordering::Less | Ordering::Equal => {
                    result.push(a[a_count].clone());
                    a_count += 1;
                }
                Ordering::Greater => {
                    result.push(b[b_count].clone());
                    b_count += 1;
                }
            }
        }

        for value in &a[a_count..] {
            result.push(value.clone());
        }
        for value in &b[b_count..] {
            result.push(value.clone());
        }

        values.clone_from_slice(&result);
    }
}
