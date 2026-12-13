use jsort::{Direction, JSortExt};
mod test_helpers;
use test_helpers::{
    ASCENDING_VALUES, DESCENDING_VALUES, DIRECTIONS, EMPTY_VALUES, EQUAL_VALUES, SINGLE_VALUE,
    STRUCT_VALUES, STRUCT_VALUES_ASCENDING_STABLE, STRUCT_VALUES_DESCENDING_STABLE,
};

#[test]
fn pigeonhole_sorts_empty_slice() {
    for direction in DIRECTIONS {
        let mut values = EMPTY_VALUES;
        values.jsort().pigeonhole().sort_by(|_| 0, direction);
        assert_eq!(values, EMPTY_VALUES);
    }
}

#[test]
fn pigeonhole_sorts_single_value() {
    for direction in DIRECTIONS {
        let mut values = SINGLE_VALUE;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|n| *n as usize, direction);
        assert_eq!(values, SINGLE_VALUE);
    }
}

#[test]
fn pigeonhole_sorts_ints() {
    const VALUES: [u8; 10] = [5, 8, 1, 3, 9, 4, 7, 2, 8, 5];
    const VALUES_ASCENDING: [u8; 10] = [1, 2, 3, 4, 5, 5, 7, 8, 8, 9];
    const VALUES_DESCENDING: [u8; 10] = [9, 8, 8, 7, 5, 5, 4, 3, 2, 1];
    for direction in DIRECTIONS {
        let mut values = VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|n| *n as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => VALUES_ASCENDING,
                Direction::Descending => VALUES_DESCENDING,
            }
        );
    }
}

#[test]
fn pigeonhole_sorts_str() {
    const VALUES: [&'static str; 10] = [
        "zebra", "penguin", "hippo", "lion", "panther", "cheetah", "giraffe", "bear", "sheep",
        "snake",
    ];
    const VALUES_ASCENDING: [&'static str; 10] = [
        "bear", "cheetah", "giraffe", "hippo", "lion", "penguin", "panther", "sheep", "snake",
        "zebra",
    ];
    const VALUES_DESCENDING: [&'static str; 10] = [
        "zebra", "sheep", "snake", "penguin", "panther", "lion", "hippo", "giraffe", "cheetah",
        "bear",
    ];
    for direction in DIRECTIONS {
        let mut values = VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|s| s.as_bytes()[0] as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => VALUES_ASCENDING,
                Direction::Descending => VALUES_DESCENDING,
            }
        )
    }
}

#[test]
fn pigeonhole_sorts_strings() {
    const VALUES: [&'static str; 10] = [
        "zebra", "penguin", "hippo", "lion", "panther", "cheetah", "giraffe", "bear", "sheep",
        "snake",
    ];
    const VALUES_ASCENDING: [&'static str; 10] = [
        "bear", "cheetah", "giraffe", "hippo", "lion", "penguin", "panther", "sheep", "snake",
        "zebra",
    ];
    const VALUES_DESCENDING: [&'static str; 10] = [
        "zebra", "sheep", "snake", "penguin", "panther", "lion", "hippo", "giraffe", "cheetah",
        "bear",
    ];
    for direction in DIRECTIONS {
        let mut values: Vec<String> = VALUES.iter().map(|v| v.to_string()).collect();
        values
            .jsort()
            .pigeonhole()
            .sort_by(|s| s.as_bytes()[0] as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => VALUES_ASCENDING
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<String>>(),
                Direction::Descending => VALUES_DESCENDING
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<String>>(),
            }
        )
    }
}

#[test]
fn pigeonhole_sorts_structs_by_key() {
    for direction in DIRECTIONS {
        let mut values = STRUCT_VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|item| item.age as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => STRUCT_VALUES_ASCENDING_STABLE,
                Direction::Descending => STRUCT_VALUES_DESCENDING_STABLE,
            }
        );
    }
}

#[test]
fn pigeonhole_sorts_equal_values() {
    for direction in DIRECTIONS {
        let mut values = EQUAL_VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|n| *n as usize, direction);
        assert_eq!(values, EQUAL_VALUES);
    }
}

#[test]
fn pigeonhole_sorts_ascending_sorted_input() {
    for direction in DIRECTIONS {
        let mut values = ASCENDING_VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|n| *n as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => ASCENDING_VALUES,
                Direction::Descending => DESCENDING_VALUES,
            }
        )
    }
}

#[test]
fn pigeonhole_sorts_descending_sorted_input() {
    for direction in DIRECTIONS {
        let mut values = DESCENDING_VALUES;
        values
            .jsort()
            .pigeonhole()
            .sort_by(|n| *n as usize, direction);
        assert_eq!(
            values,
            match direction {
                Direction::Ascending => ASCENDING_VALUES,
                Direction::Descending => DESCENDING_VALUES,
            }
        )
    }
}
