use crate::Direction;
use rand::random_range;
use std::cmp::Ordering;

/// Naive is stable when sorting by key, unstable when sorting by Ord. For example #[derive(Ord)] Struct x would be unstable
/// Lomuto is unstable
/// Hoares is unstable
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Partition {
    Naive,
    Lomuto,
    Hoares,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pivot {
    First,
    Last,
    Middle,
    Random,
}

pub struct Quick<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Quick<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }
}

impl<'a, T: Clone> Quick<'a, T> {
    pub fn sort_by<F>(self, mut compare: F, pivot_type: Pivot, partition_type: Partition)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        match partition_type {
            Partition::Lomuto => lomuto_partition(self.values, &mut compare, &pivot_type),
            Partition::Hoares => hoares_partition(self.values, &mut compare, &pivot_type),
            Partition::Naive => naive_partition(self.values, &mut compare, &pivot_type),
        }
    }

    pub fn sort(self, direction: Direction, pivot_type: Pivot, partition_type: Partition)
    where
        T: Ord,
    {
        self.sort_by(
            |a, b| match direction {
                Direction::Ascending => a.cmp(b),
                Direction::Descending => b.cmp(a),
            },
            pivot_type,
            partition_type,
        );
    }

    pub fn sort_by_key<K, F>(
        self,
        mut key: F,
        direction: Direction,
        pivot_type: Pivot,
        partition_type: Partition,
    ) where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.sort_by(
            |a, b| match direction {
                Direction::Ascending => key(a).cmp(&key(b)),
                Direction::Descending => key(b).cmp(&key(a)),
            },
            pivot_type,
            partition_type,
        );
    }
}

fn lomuto_partition<T, F>(values: &mut [T], compare: &mut F, pivot_type: &Pivot)
where
    F: FnMut(&T, &T) -> Ordering,
{
    if values.len() > 1 {
        let pivot = match pivot_type {
            Pivot::First => 0,
            Pivot::Last => values.len() - 1,
            Pivot::Middle => values.len() / 2,
            Pivot::Random => random_range(0..values.len()),
        };

        let last = values.len() - 1;
        values.swap(pivot, last);

        let mut boundary = 0;
        for i in 0..last {
            if compare(&values[i], &values[last]) == Ordering::Less {
                values.swap(i, boundary);
                boundary += 1;
            }
        }

        values.swap(boundary, last);

        lomuto_partition(&mut values[..boundary], compare, pivot_type);
        lomuto_partition(&mut values[boundary + 1..], compare, pivot_type);
    }
}

fn hoares_partition<T, F>(values: &mut [T], compare: &mut F, pivot_type: &Pivot)
where
    F: FnMut(&T, &T) -> Ordering,
{
    if values.len() > 1 {
        let pivot = match pivot_type {
            Pivot::First => 0,
            Pivot::Last => values.len() - 1,
            Pivot::Middle => values.len() / 2,
            Pivot::Random => random_range(0..values.len()),
        };
        values.swap(0, pivot);
        let mut pivot_index = 0;
        let mut left_index = 0;
        let mut right_index = values.len() - 1;

        loop {
            while compare(&values[left_index], &values[pivot_index]) == Ordering::Less {
                left_index += 1;
            }
            while compare(&values[right_index], &values[pivot_index]) == Ordering::Greater {
                right_index -= 1;
            }
            if left_index >= right_index {
                break;
            }
            values.swap(left_index, right_index);
            if pivot_index == left_index {
                pivot_index = right_index;
            } else if pivot_index == right_index {
                pivot_index = left_index;
            }
            left_index += 1;
            right_index -= 1;
        }

        let (left, right) = values.split_at_mut(right_index + 1);
        hoares_partition(left, compare, pivot_type);
        hoares_partition(right, compare, pivot_type);
    }
}

fn naive_partition<T, F>(values: &mut [T], compare: &mut F, pivot_type: &Pivot)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    if values.len() > 1 {
        let pivot = match pivot_type {
            Pivot::First => 0,
            Pivot::Last => values.len() - 1,
            Pivot::Middle => values.len() / 2,
            Pivot::Random => random_range(0..values.len()),
        };
        let mut less: Vec<T> = Vec::new();
        let mut greater: Vec<T> = Vec::new();
        let mut equal: Vec<T> = Vec::new();

        for i in 0..values.len() {
            match compare(&values[i], &values[pivot]) {
                Ordering::Equal => equal.push(values[i].clone()),
                Ordering::Greater => greater.push(values[i].clone()),
                Ordering::Less => less.push(values[i].clone()),
            }
        }

        naive_partition(&mut less, compare, pivot_type);
        naive_partition(&mut greater, compare, pivot_type);

        let result = less.into_iter().chain(equal).chain(greater);
        for (destination, value) in values.iter_mut().zip(result) {
            *destination = value;
        }
    }
}
