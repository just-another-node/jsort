use crate::Direction;
use crate::algorithms::insertion::insertion;

pub struct Bucket<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Bucket<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut key: F, direction: Direction)
    where
        T: Clone,
        F: FnMut(&T) -> usize,
    {
        let length = self.values.len();
        if length == 0 {
            return;
        }

        let mut buckets: Vec<Vec<T>> = std::iter::repeat_with(|| Vec::new()).take(length).collect();

        let min = self.values.iter().map(&mut key).min().unwrap();
        let max = self.values.iter().map(&mut key).max().unwrap();
        let range = max - min + 1;

        for i in 0..length {
            let bucket_index =
                (((key(&self.values[i]) - min) as u128 * length as u128) / range as u128) as usize;
            let bucket_index = bucket_index.min(length - 1);
            buckets[bucket_index].push(self.values[i].clone());
        }

        for i in 0..length {
            insertion(&mut buckets[i], &mut |a, b| match direction {
                Direction::Ascending => key(a).cmp(&key(b)),
                Direction::Descending => key(b).cmp(&key(a)),
            })
        }

        let mut index = 0;
        match direction {
            Direction::Ascending => {
                for bucket in buckets.iter() {
                    for value in bucket {
                        self.values[index] = value.clone();
                        index += 1;
                    }
                }
            }
            Direction::Descending => {
                for bucket in buckets.iter().rev() {
                    for value in bucket {
                        self.values[index] = value.clone();
                        index += 1;
                    }
                }
            }
        }
    }
}
