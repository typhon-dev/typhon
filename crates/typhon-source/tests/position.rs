//! Regression coverage for lexicographic source-position ordering.

use std::cmp;

use typhon_macros::unused_deps;
use typhon_source::types::Position;

unused_deps![rustc_hash];

#[test]
fn test_ordering_cross_line_uses_line_before_column() {
    let earlier = Position::new(1, 5, 4);
    let later = Position::new(2, 1, 6);

    assert!(earlier.precedes(&later));
    assert!(earlier < later);
    assert!(later > earlier);
    assert_eq!(earlier.cmp(&later), cmp::Ordering::Less);
    assert_eq!(earlier.partial_cmp(&later), Some(cmp::Ordering::Less));
}

#[test]
fn test_ordering_line_takes_priority_over_offset() {
    // Public coordinates need not agree with byte offsets; Ord remains lexicographic.
    let earlier_line = Position::new(1, 1, 10);
    let later_line = Position::new(2, 1, 0);

    assert!(earlier_line < later_line);
    assert_eq!(earlier_line.cmp(&later_line), cmp::Ordering::Less);
    assert_eq!(earlier_line.partial_cmp(&later_line), Some(cmp::Ordering::Less));
    assert!(later_line.precedes(&earlier_line));
}

#[test]
fn test_ordering_same_coordinates_uses_offset_as_tiebreaker() {
    let earlier_offset = Position::new(2, 3, 5);
    let later_offset = Position::new(2, 3, 6);

    assert!(earlier_offset < later_offset);
    assert!(later_offset > earlier_offset);
    assert_eq!(earlier_offset.cmp(&later_offset), cmp::Ordering::Less);
    assert_eq!(earlier_offset.partial_cmp(&later_offset), Some(cmp::Ordering::Less));
    assert_ne!(earlier_offset, later_offset);
    assert!(earlier_offset.precedes(&later_offset));

    let identical = Position::new(2, 3, 5);

    assert_eq!(earlier_offset, identical);
    assert_eq!(earlier_offset.cmp(&identical), cmp::Ordering::Equal);
    assert_eq!(earlier_offset.partial_cmp(&identical), Some(cmp::Ordering::Equal));
    assert!(!earlier_offset.precedes(&identical));
}

#[test]
fn test_ordering_same_line_uses_column_before_offset() {
    let earlier_column = Position::new(2, 1, 10);
    let later_column = Position::new(2, 3, 5);

    assert!(earlier_column < later_column);
    assert!(later_column > earlier_column);
    assert_eq!(earlier_column.cmp(&later_column), cmp::Ordering::Less);
    assert_eq!(earlier_column.partial_cmp(&later_column), Some(cmp::Ordering::Less));
    assert!(later_column.precedes(&earlier_column));
}
