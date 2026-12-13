use jsort::{Direction, Partition, Pivot};

pub const PARTITIONS: [Partition; 3] = [Partition::Naive, Partition::Hoares, Partition::Lomuto];
pub const PIVOTS: [Pivot; 4] = [Pivot::First, Pivot::Last, Pivot::Middle, Pivot::Random];
pub const DIRECTIONS: [Direction; 2] = [Direction::Ascending, Direction::Descending];

pub const EMPTY_VALUES: [u8; 0] = [];
pub const SINGLE_VALUE: [u8; 1] = [1];

pub const INT_VALUES: [i8; 10] = [1, 3, 5, 9, 2, -7, 6, 3, 8, 4];
pub const INT_VALUES_ASCENDING: [i8; 10] = [-7, 1, 2, 3, 3, 4, 5, 6, 8, 9];
pub const INT_VALUES_DESCENDING: [i8; 10] = [9, 8, 6, 5, 4, 3, 3, 2, 1, -7];

pub const FLOAT_VALUES: [f32; 10] = [1.4, 9.2, 3.7, 1.1, -5.8, 4.3, 3.7, 4.2, 6.3, 8.5];
pub const FLOAT_VALUES_ASCENDING: [f32; 10] = [-5.8, 1.1, 1.4, 3.7, 3.7, 4.2, 4.3, 6.3, 8.5, 9.2];
pub const FLOAT_VALUES_DESCENDING: [f32; 10] = [9.2, 8.5, 6.3, 4.3, 4.2, 3.7, 3.7, 1.4, 1.1, -5.8];

pub const STR_VALUES: [&'static str; 10] = [
    "zebra", "penguin", "hippo", "lion", "panther", "cheetah", "giraffe", "bear", "sheep", "snake",
];
pub const STR_VALUES_ASCENDING: [&'static str; 10] = [
    "bear", "cheetah", "giraffe", "hippo", "lion", "panther", "penguin", "sheep", "snake", "zebra",
];
pub const STR_VALUES_DESCENDING: [&'static str; 10] = [
    "zebra", "snake", "sheep", "penguin", "panther", "lion", "hippo", "giraffe", "cheetah", "bear",
];

pub const EQUAL_VALUES: [u8; 10] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
pub const ASCENDING_VALUES: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
pub const DESCENDING_VALUES: [u8; 10] = [10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    pub age: u8,
    name: &'static str,
}
pub const STRUCT_VALUES: [Person; 10] = [
    Person {
        age: 32,
        name: "Bob",
    },
    Person {
        age: 24,
        name: "Jane",
    },
    Person {
        age: 47,
        name: "Ben",
    },
    Person {
        age: 39,
        name: "Kate",
    },
    Person {
        age: 26,
        name: "Fred",
    },
    Person {
        age: 32,
        name: "Linda",
    },
    Person {
        age: 53,
        name: "Alex",
    },
    Person {
        age: 81,
        name: "Lisa",
    },
    Person {
        age: 75,
        name: "George",
    },
    Person {
        age: 49,
        name: "Charlotte",
    },
];
pub const STRUCT_VALUES_ASCENDING_STABLE: [Person; 10] = [
    Person {
        age: 24,
        name: "Jane",
    },
    Person {
        age: 26,
        name: "Fred",
    },
    Person {
        age: 32,
        name: "Bob",
    },
    Person {
        age: 32,
        name: "Linda",
    },
    Person {
        age: 39,
        name: "Kate",
    },
    Person {
        age: 47,
        name: "Ben",
    },
    Person {
        age: 49,
        name: "Charlotte",
    },
    Person {
        age: 53,
        name: "Alex",
    },
    Person {
        age: 75,
        name: "George",
    },
    Person {
        age: 81,
        name: "Lisa",
    },
];
pub const STRUCT_VALUES_DESCENDING_STABLE: [Person; 10] = [
    Person {
        age: 81,
        name: "Lisa",
    },
    Person {
        age: 75,
        name: "George",
    },
    Person {
        age: 53,
        name: "Alex",
    },
    Person {
        age: 49,
        name: "Charlotte",
    },
    Person {
        age: 47,
        name: "Ben",
    },
    Person {
        age: 39,
        name: "Kate",
    },
    Person {
        age: 32,
        name: "Bob",
    },
    Person {
        age: 32,
        name: "Linda",
    },
    Person {
        age: 26,
        name: "Fred",
    },
    Person {
        age: 24,
        name: "Jane",
    },
];
