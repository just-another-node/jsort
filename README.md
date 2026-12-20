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

| Algorithm               | 10     | 100    | 1,000  | 10,000   | 100,000 |
| ----------------------- | ------ | ------ | ------ | -------- | ------- |
| Bubble                  | 370ns  | 0.02ms | 1.47ms | 130.14ms | 21.95s  |
| Bucket                  | 2235ns | 5395ns | 0.02ms | 0.12ms   | 0.84ms  |
| Counting                | 1668ns | 1124ns | 5741ns | 0.03ms   | 0.27ms  |
| Cycle                   | 575ns  | 0.01ms | 0.69ms | 66.91ms  | 6.56s   |
| Heap                    | 514ns  | 6216ns | 0.10ms | 1.23ms   | 18.32ms |
| Insertion               | 372ns  | 6068ns | 0.41ms | 38.23ms  | 3.90s   |
| IntroSort               | 922ns  | 7164ns | 0.39ms | 36.48ms  | 6.74s   |
| Merge                   | 4206ns | 0.02ms | 0.14ms | 1.57ms   | 17.66ms |
| Merge 3 Way             | 2883ns | 9520ns | 0.10ms | 1.08ms   | 13.80ms |
| Pigeonhole              | 4608ns | 3804ns | 0.02ms | 0.07ms   | 0.47ms  |
| Quick (Naive - First)   | 2000ns | 0.02ms | 0.17ms | 1.77ms   | 18.39ms |
| Quick (Naive - Last     | 1660ns | 0.02ms | 0.17ms | 1.75ms   | 18.47ms |
| Quick (Naive - Middle)  | 1929ns | 0.02ms | 0.17ms | 1.79ms   | 18.42ms |
| Quick (Naive - Random   | 2154ns | 0.02ms | 0.18ms | 1.83ms   | 18.71ms |
| Quick (Lomuto - First)  | 516ns  | 3845ns | 0.06ms | 0.67ms   | 8.69ms  |
| Quick (Lomuto - Last)   | 341ns  | 3574ns | 0.06ms | 0.65ms   | 8.64ms  |
| Quick (Lomuto - Middle) | 318ns  | 3700ns | 0.06ms | 0.65ms   | 8.70ms  |
| Quick (Lomuto - Random) | 616ns  | 4562ns | 0.06ms | 0.73ms   | 9.27ms  |
| Quick (Hoares - First)  | 874ns  | 7968ns | 0.10ms | 1.06ms   | 12.60ms |
| Quick (Hoares - Last)   | 726ns  | 8191ns | 0.10ms | 1.05ms   | 12.78ms |
| Quick (Hoares - Middle) | 772ns  | 8083ns | 0.10ms | 1.04ms   | 12.37ms |
| Quick (Hoares - Random) | 1329ns | 8666ns | 0.10ms | 1.11ms   | 13.21ms |
| Radix                   | 2758ns | 2679ns | 0.02ms | 0.13ms   | 1.25ms  |
| Selection (Stable)      | 781ns  | 0.02ms | 1.04ms | 47.08ms  | 4.08s   |
| Selection (Unstable)    | 374ns  | 0.02ms | 1.50ms | 40.96ms  | 3.08s   |
| TimSort                 | 1095ns | 0.02ms | 0.49ms | 38.91ms  | 3.94s   |

You can learn how the benchmarks are done and view the benchmark code here: [jsort-benchmarks](https://github.com/just-another-node/jsort-benchmarks)

## License

jsort is dual-licensed under:

- [MIT License](/LICENSE-MIT)
- [Apache License, Version 2.0](/LICENSE-APACHE)

You may choose either license.
