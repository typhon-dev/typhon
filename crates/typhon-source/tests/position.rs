//! Regression coverage for lexicographic source-position ordering.

use std::cmp;

use typhon_macros::unused_deps;
use typhon_source::types::{FileId, Position, Source, SourceFile};

unused_deps![rustc_hash];

#[test]
fn test_identical_positions_compare_equal() {
    let position = Position::new(2, 3, 5);
    let identical = Position::new(2, 3, 5);

    assert_eq!(position, identical);
    assert_eq!(position.cmp(&identical), cmp::Ordering::Equal);
    assert_eq!(position.partial_cmp(&identical), Some(cmp::Ordering::Equal));
    assert!(!position.precedes(&identical));
}

#[rstest::rstest]
#[case::lf("é\nx", 3)]
#[case::crlf("é\r\nx", 4)]
#[case::cr("é\rx", 3)]
fn physical_lines_keep_original_offsets(#[case] text: &str, #[case] second: usize) {
    let source = Source::new(text);
    let file = SourceFile::new(FileId::new(1), "lines.ty".to_owned(), text.to_owned());
    let first = Position::new(1, 1, 0);
    let next = Position::new(2, 1, second);

    assert_eq!(source.line_starts, [0, second]);
    assert_eq!(file.line_starts, source.line_starts);
    assert_eq!(source.position_from_offset(second), next);
    assert_eq!(file.position_from_offset(second), next);
    assert_eq!(source.line_at_position(first), "é");
    assert_eq!(file.line_at_position(first), "é");
    assert_eq!(source.line_at_position(next), "x");
    assert_eq!(file.line_at_position(next), "x");
}

// Public coordinates need not agree with byte offsets. Ord compares (line, column, offset),
// while precedes compares only byte offsets.
#[rstest::rstest]
#[case::line_before_column(Position::new(1, 5, 4), Position::new(2, 1, 6), true)]
#[case::line_before_offset(Position::new(1, 1, 10), Position::new(2, 1, 0), false)]
#[case::column_before_offset(Position::new(2, 1, 10), Position::new(2, 3, 5), false)]
#[case::offset_breaks_ties(Position::new(2, 3, 5), Position::new(2, 3, 6), true)]
fn test_ordering(#[case] earlier: Position, #[case] later: Position, #[case] offsets_agree: bool) {
    assert!(earlier < later);
    assert!(later > earlier);
    assert_ne!(earlier, later);
    assert_eq!(earlier.cmp(&later), cmp::Ordering::Less);
    assert_eq!(earlier.partial_cmp(&later), Some(cmp::Ordering::Less));
    assert_eq!(earlier.precedes(&later), offsets_agree);
    assert_eq!(later.precedes(&earlier), !offsets_agree);
}
