use crate::Direction;
use crate::algorithms::{insertion::insertion, merge::merge};
use std::cmp::{Ordering, min};

const MIN_RUN: usize = 32;

pub struct TimSort<'a, T> {
    values: &'a mut [T],
}
impl<'a, T> TimSort<'a, T> {
    pub(crate) fn new(values: &'a mut [T]) -> Self {
        Self { values }
    }

    pub fn sort_by<F>(self, mut compare: F)
    where
        T: Clone,
        F: FnMut(&T, &T) -> Ordering,
    {
        let length = self.values.len();

        if length <= 1 {
            return;
        }

        let min_run = calculate_min_run(length);
        let mut runs: Vec<(usize, usize)> = Vec::new();

        let mut i = 0;
        while i < length {
            let mut run_end = find_run(self.values, i, &mut compare);
            let run_length = run_end - i;

            if run_length < min_run {
                let end = min(i + min_run, length);
                insertion(self.values, &mut compare);
                run_end = end;
            }

            runs.push((i, run_end));
            collapse_runs(self.values, &mut runs, &mut compare);
            i = run_end;
        }

        force_collapse(self.values, &mut runs, &mut compare);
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

fn calculate_min_run(n: usize) -> usize {
    let mut n = n;
    let mut r = 0;

    while n >= MIN_RUN * 2 {
        r |= n & 1;
        n >>= 1;
    }

    n + r
}

fn find_run<T, F>(values: &mut [T], start: usize, compare: &mut F) -> usize
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = values.len();
    let mut end = start + 1;

    if end == n {
        return end;
    }

    if compare(&values[end], &values[start]) == Ordering::Less {
        while end < n && compare(&values[end], &values[end - 1]) == Ordering::Less {
            end += 1;
        }
        values[start..end].reverse();
    } else {
        while end < n && compare(&values[end], &values[end - 1]) != Ordering::Less {
            end += 1;
        }
    }

    end
}

fn merge_at<T, F>(values: &mut [T], runs: &mut Vec<(usize, usize)>, index: usize, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    let (l, _) = runs[index];
    let (_, r) = runs[index + 1];
    merge(values, compare);
    runs[index] = (l, r);
    runs.remove(index + 1);
}

fn collapse_runs<T, F>(values: &mut [T], runs: &mut Vec<(usize, usize)>, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    loop {
        let n = runs.len();
        if n <= 1 {
            break;
        }

        let b = runs[n - 2].1 - runs[n - 2].0;
        let c = runs[n - 1].1 - runs[n - 1].0;

        if n >= 3 {
            let a = runs[n - 3].1 - runs[n - 3].0;

            if a <= b + c || b <= c {
                if a < c {
                    merge_at(values, runs, n - 3, compare);
                } else {
                    merge_at(values, runs, n - 2, compare);
                }
                continue;
            }
        } else if b <= c {
            merge_at(values, runs, n - 2, compare);
            continue;
        }

        break;
    }
}

fn force_collapse<T, F>(values: &mut [T], runs: &mut Vec<(usize, usize)>, compare: &mut F)
where
    T: Clone,
    F: FnMut(&T, &T) -> Ordering,
{
    while runs.len() > 1 {
        let n = runs.len();

        if n >= 3 {
            let a = runs[n - 3].1 - runs[n - 3].0;
            let c = runs[n - 1].1 - runs[n - 1].0;

            if a < c {
                merge_at(values, runs, n - 3, compare);
                continue;
            }
        }

        merge_at(values, runs, n - 2, compare);
    }
}
