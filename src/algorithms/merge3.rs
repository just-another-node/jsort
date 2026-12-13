use crate::Direction;
use std::cmp::Ordering;

pub struct Merge3<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Merge3<'a, T>
where
    T: Clone + std::fmt::Debug,
{
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        divide(self.values, &mut compare);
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

fn divide<'a, T, F>(values: &'a mut [T], compare: &mut F)
where
    T: Clone + std::fmt::Debug,
    F: FnMut(&T, &T) -> Ordering,
{
    if values.len() > 1 {
        let first_split = values.len() / 3;
        let (a, b) = values.split_at_mut(first_split);
        let second_split = b.len() / 2;
        let (b, c) = b.split_at_mut(second_split);

        divide(a, compare);
        divide(b, compare);
        divide(c, compare);

        let result = merge(a, b, c, compare);
        values.clone_from_slice(&result);
    }
}

fn merge<T, F>(a: &[T], b: &[T], c: &[T], compare: &mut F) -> Vec<T>
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let mut result = Vec::with_capacity(a.len() + b.len() + c.len());
    let mut a_index = 0;
    let mut b_index = 0;
    let mut c_index = 0;

    while a_index < a.len() || b_index < b.len() || c_index < c.len() {
        let mut smallest: Option<usize> = None;

        if a_index < a.len() {
            smallest = Some(0);
        }

        if b_index < b.len() {
            smallest = match smallest {
                Some(0) if compare(&a[a_index], &b[b_index]) != Ordering::Greater => Some(0),
                _ => Some(1),
            }
        }

        if c_index < c.len() {
            smallest = match smallest {
                Some(0) if compare(&a[a_index], &c[c_index]) != Ordering::Greater => Some(0),
                Some(1) if compare(&b[b_index], &c[c_index]) != Ordering::Greater => Some(1),
                _ => Some(2),
            }
        }

        match smallest.unwrap() {
            0 => {
                result.push(a[a_index].clone());
                a_index += 1;
            }
            1 => {
                result.push(b[b_index].clone());
                b_index += 1;
            }
            2 => {
                result.push(c[c_index].clone());
                c_index += 1;
            }
            _ => unreachable!(),
        }
    }

    result
}
