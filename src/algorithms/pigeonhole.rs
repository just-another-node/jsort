use crate::Direction;

pub struct Pigeonhole<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Pigeonhole<'a, T> {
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

        let min = self.values.iter().map(&mut key).min().unwrap();
        let max = self.values.iter().map(&mut key).max().unwrap();
        let range = max - min + 1;

        let mut pigeonholes: Vec<Vec<T>> =
            std::iter::repeat_with(|| Vec::new()).take(range).collect();

        for i in 0..length {
            pigeonholes[key(&self.values[i]) - min].push(self.values[i].clone());
        }

        let mut index = 0;
        match direction {
            Direction::Ascending => {
                for hole in pigeonholes {
                    for value in hole {
                        self.values[index] = value;
                        index += 1;
                    }
                }
            }
            Direction::Descending => {
                for hole in pigeonholes.into_iter().rev() {
                    for value in hole {
                        self.values[index] = value;
                        index += 1;
                    }
                }
            }
        }
    }
}
