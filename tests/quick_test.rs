use jsort::{Direction, JSortExt, Partition};
mod test_helpers;
use test_helpers::{
    ASCENDING_VALUES, DESCENDING_VALUES, DIRECTIONS, EMPTY_VALUES, EQUAL_VALUES, FLOAT_VALUES,
    FLOAT_VALUES_ASCENDING, FLOAT_VALUES_DESCENDING, INT_VALUES, INT_VALUES_ASCENDING,
    INT_VALUES_DESCENDING, PARTITIONS, PIVOTS, SINGLE_VALUE, STR_VALUES, STR_VALUES_ASCENDING,
    STR_VALUES_DESCENDING, STRUCT_VALUES, STRUCT_VALUES_ASCENDING_STABLE,
    STRUCT_VALUES_DESCENDING_STABLE,
};

#[test]
fn quick_sorts_empty_slice() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = EMPTY_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(values, EMPTY_VALUES);
            }
        }
    }
}

#[test]
fn quick_sorts_single_value() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = SINGLE_VALUE;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(values, SINGLE_VALUE);
            }
        }
    }
}

#[test]
fn quick_sorts_ints() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = INT_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => INT_VALUES_ASCENDING,
                        Direction::Descending => INT_VALUES_DESCENDING,
                    }
                );
            }
        }
    }
}

#[test]
fn quick_sorts_floats() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = FLOAT_VALUES;
                values.jsort().quick().sort_by(
                    |a, b| match direction {
                        Direction::Ascending => a.partial_cmp(b).unwrap(),
                        Direction::Descending => b.partial_cmp(a).unwrap(),
                    },
                    pivot,
                    partition,
                );
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => FLOAT_VALUES_ASCENDING,
                        Direction::Descending => FLOAT_VALUES_DESCENDING,
                    }
                )
            }
        }
    }
}

#[test]
fn quick_sorts_str() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = STR_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => STR_VALUES_ASCENDING,
                        Direction::Descending => STR_VALUES_DESCENDING,
                    }
                )
            }
        }
    }
}

#[test]
fn quick_sorts_strings() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values: Vec<String> = STR_VALUES.iter().map(|v| v.to_string()).collect();
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => STR_VALUES_ASCENDING
                            .iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<String>>(),
                        Direction::Descending => STR_VALUES_DESCENDING
                            .iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<String>>(),
                    }
                )
            }
        }
    }
}

#[test]
fn quick_sorts_structs_by_key() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = STRUCT_VALUES;
                values
                    .jsort()
                    .quick()
                    .sort_by_key(|item| item.age, direction, pivot, partition);
                match partition {
                    // Naive is table here because we are sorting by key
                    Partition::Naive => {
                        assert_eq!(
                            values,
                            match direction {
                                Direction::Ascending => STRUCT_VALUES_ASCENDING_STABLE,
                                Direction::Descending => STRUCT_VALUES_DESCENDING_STABLE,
                            }
                        )
                    }
                    // Hoares and Lomuto are always unstable
                    Partition::Hoares | Partition::Lomuto => {
                        let mut in_order = true;
                        let mut last_age_asc = 0;
                        let mut last_age_desc = 100;
                        for val in values {
                            match direction {
                                Direction::Ascending => {
                                    if val.age < last_age_asc {
                                        in_order = false;
                                    }
                                    last_age_asc = val.age;
                                }
                                Direction::Descending => {
                                    if val.age > last_age_desc {
                                        in_order = false;
                                    }
                                    last_age_desc = val.age;
                                }
                            }
                        }
                        assert!(in_order)
                    }
                }
            }
        }
    }
}

#[test]
fn quick_sorts_structs_by_ord() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = STRUCT_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);

                // Naive, Hoares, and Lomuto are all unstable when sorting by Ord
                let mut in_order = true;
                let mut last_age_asc = 0;
                let mut last_age_desc = 100;
                for val in values {
                    match direction {
                        Direction::Ascending => {
                            if val.age < last_age_asc {
                                in_order = false;
                            }
                            last_age_asc = val.age;
                        }
                        Direction::Descending => {
                            if val.age > last_age_desc {
                                in_order = false;
                            }
                            last_age_desc = val.age;
                        }
                    }
                }
                assert!(in_order)
            }
        }
    }
}

#[test]
fn quick_sorts_equal_values() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = EQUAL_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(values, EQUAL_VALUES);
            }
        }
    }
}

#[test]
fn quick_sorts_ascending_sorted_input() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = ASCENDING_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => ASCENDING_VALUES,
                        Direction::Descending => DESCENDING_VALUES,
                    }
                )
            }
        }
    }
}

#[test]
fn quick_sorts_descending_sorted_input() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            for direction in DIRECTIONS {
                let mut values = DESCENDING_VALUES;
                values.jsort().quick().sort(direction, pivot, partition);
                assert_eq!(
                    values,
                    match direction {
                        Direction::Ascending => ASCENDING_VALUES,
                        Direction::Descending => DESCENDING_VALUES,
                    }
                )
            }
        }
    }
}

#[test]
fn quick_sorts_using_custom_cmp() {
    for partition in PARTITIONS {
        for pivot in PIVOTS {
            let mut values = INT_VALUES;
            values
                .jsort()
                .quick()
                .sort_by(|a, b| a.cmp(b), pivot, partition);
            assert_eq!(values, INT_VALUES_ASCENDING);
        }
    }
}
