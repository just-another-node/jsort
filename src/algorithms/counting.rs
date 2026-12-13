use crate::Direction;

pub struct Counting<'a, T> {
    values: &'a mut [T],
}

impl<'a, T> Counting<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut key: F, direction: Direction)
    where
        T: Clone,
        F: FnMut(&T) -> usize,
    {
        if self.values.len() == 0 {
            return;
        }
        counting(self.values, &mut key, direction);
    }
}

pub fn counting<T, F>(values: &mut [T], key: &mut F, direction: Direction)
where
    T: Clone,
    F: FnMut(&T) -> usize,
{
    let max_value = values.iter().map(|value| key(value)).max().unwrap();

    let mut count = vec![0; max_value + 1];

    for value in values.iter() {
        count[key(value)] += 1;
    }

    match direction {
        Direction::Ascending => {
            for i in 1..=max_value {
                count[i] += count[i - 1];
            }
        }
        Direction::Descending => {
            for i in (0..max_value).rev() {
                count[i] += count[i + 1];
            }
        }
    }

    let mut output: Vec<Option<T>> = std::iter::repeat_with(|| None).take(values.len()).collect();

    for value in values.iter().rev() {
        let k = key(value);
        let position = count[k] - 1;

        output[position] = Some(value.clone());
        count[k] -= 1;
    }

    for (i, value) in output.into_iter().enumerate() {
        values[i] = value.unwrap();
    }
}
