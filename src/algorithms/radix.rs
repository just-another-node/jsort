use crate::Direction;
use crate::algorithms::counting::counting;

pub struct Radix<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Radix<'a, T> {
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

        let max_value = self.values.iter().map(|value| key(value)).max().unwrap();

        let mut expression = 1;
        while max_value / expression > 0 {
            counting(self.values, &mut key, direction);
            expression *= 10;
        }
    }
}
