# jsort

jsort is the culmination of a hyper-fixation on sorting algorithms.

With jsort you can do:

- Bubble Sort
- Bucket Sort
- Counting Sort
- Cycle Sort
- Heap Sort
- Insertion Sort
- IntroSort
- Merge Sort
- 3 Way Merge Sort
- Pigeonhole Sort
- Quick Sort (Naive, Lomuto, and Hoares)
- Radix Sort
- Selection Sort (Stable & Unstable)
- TimSort

## Install

To install jsort, simple run the following command in your project directory:

`cargo add jsort`

## Usage

### Bubble

```rust
use jsort::{JSortExt, Direction};
data.jsort().bubble().sort(Direction::Ascending);
data.jsort().bubble().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().bubble().sort_by(|a, b| a.cmp(b))
```

### Bucket

```rust
use jsort::{JSortExt, Direction};
data.jsort().bucket().sort_by(|n| *n as usize, Direction::Ascending); // Integers
data.jsort().bucket().sort_by(|s| s.as_bytes()[0] as usize, Direction::Descending); // Strings
data.jsort().bucket().sort_by(|item| item.age as usize, Direction::Ascending); // Structs
```

### Counting

```rust
use jsort::{JSortExt, Direction};
data.jsort().counting().sort_by(|n| *n as usize, Direction::Ascending); // Integers
data.jsort().counting().sort_by(|s| s.as_bytes()[0] as usize, Direction::Descending); // Strings
data.jsort().counting().sort_by(|item| item.age as usize, Direction::Ascending); // Structs
```

### Cycle

```rust
use jsort::{JSortExt, Direction};
data.jsort().cycle().sort(Direction::Ascending);
data.jsort().cycle().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().cycle().sort_by(|a, b| a.cmp(b))
```

### Heap

```rust
use jsort::{JSortExt, Direction};
data.jsort().heap().sort(Direction::Ascending);
data.jsort().heap().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().heap().sort_by(|a, b| a.cmp(b))
```

### Insertion

```rust
use jsort::{JSortExt, Direction};
data.jsort().cycle().sort(Direction::Ascending);
data.jsort().cycle().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().cycle().sort_by(|a, b| a.cmp(b))
```

### IntroSort

```rust
use jsort::{JSortExt, Direction};
data.jsort().introsort().sort(Direction::Ascending);
data.jsort().introsort().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().introsort().sort_by(|a, b| a.cmp(b))
```

### Merge

```rust
use jsort::{JSortExt, Direction};
data.jsort().merge().sort(Direction::Ascending);
data.jsort().merge().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().merge().sort_by(|a, b| a.cmp(b))
```

### 3-Way Merge

```rust
use jsort::{JSortExt, Direction};
data.jsort().merge_3_way().sort(Direction::Ascending);
data.jsort().merge_3_way().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().merge_3_way().sort_by(|a, b| a.cmp(b))
```

### Pigeonhole

```rust
use jsort::{JSortExt, Direction};
data.jsort().pigeonhole().sort_by(|n| *n as usize, Direction::Ascending); // Integers
data.jsort().pigeonhole().sort_by(|s| s.as_bytes()[0] as usize, Direction::Descending); // Strings
data.jsort().pigeonhole().sort_by(|item| item.age as usize, Direction::Ascending); // Structs
```

### Quick

```rust
use jsort::{JSortExt, Direction, Pivot, Partition};
data.jsort().quick().sort(Direction::Ascending, Pivot::First, Partition::Naive);
data.jsort().quick().sort_by_key(|item| item.id, Direction::Descending, Pivot::Last, Partition::Lomuto);
data.jsort().quick().sort_by(|a, b| a.cmp(b), Pivot::Middle, Partition::Hoares)
data.jsort().quick().sort_by(|a, b| a.cmp(b), Pivot::Random, Partition::Naive)
```

### Radix

```rust
use jsort::{JSortExt, Direction};
data.jsort().radix().sort_by(|n| *n as usize, Direction::Ascending); // Integers
data.jsort().radix().sort_by(|s| s.as_bytes()[0] as usize, Direction::Descending); // Strings
data.jsort().radix().sort_by(|item| item.age as usize, Direction::Ascending); // Structs
```

### Selection

```rust
use jsort::{JSortExt, Direction};
data.jsort().selection().stable(Direction::Ascending);
data.jsort().selection().stable_by_key(|item| item.id, Direction::Descending);
data.jsort().selection().stable_by(|a, b| a.cmp(b))

data.jsort().selection().unstable(Direction::Ascending);
data.jsort().selection().unstable_by_key(|item| item.id, Direction::Descending);
data.jsort().selection().unstable_by(|a, b| a.cmp(b))
```

### TimSort

```rust
use jsort::{JSortExt, Direction};
data.jsort().timsort().sort(Direction::Ascending);
data.jsort().timsort().sort_by_key(|item| item.id, Direction::Descending);
data.jsort().timsort().sort_by(|a, b| a.cmp(b))
```

## Benchmarks

These benchmarks are based on algorithms which I haven't gone through and optimised yet. Optimised versions coming soon.

The data used for the benchmarks is generated randomly.

| Algorithm            | 10  | 50  | 100 | 500 | 1000 | 5000 | 10,000 | 50,000 | 100,000 | 500,000 | 1,000,000 |
| -------------------- | --- | --- | --- | --- | ---- | ---- | ------ | ------ | ------- | ------- | --------- |
| Bubble               | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Bucket               | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Counting             | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Cycle                | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Heap                 | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Insertion            | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| IntroSort            | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Merge                | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| 3-Way Merge          | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Pigeonhole           | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Quick (Naive)        | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Quick (Lomuto)       | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Quick (Hoares)       | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Radix                | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Selection (Stable)   | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| Selection (Unstable) | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |
| TimSort              | ?s  | ?s  | ?s  | ?s  | ?s   | ?s   | ?s     | ?s     | ?s      | ?s      | ?s        |

Note: Quick sort times are the average of the times for each pivot type.

You can view the benchmark code here: [https://](???)

## License

jsort is dual-licensed under:

- [MIT License](/LICENSE-MIT)
- [Apache License, Version 2.0](/LICENSE-APACHE)

You may choose either license.
