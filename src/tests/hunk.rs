use crate::hunk::Hunk;

use std::ops::Range;

fn hunk(old: Range<usize>, new: Range<usize>) -> Hunk {
    Hunk { old, new }
}

#[test]
fn given_two_texts_when_compared_then_lines_count_from_zero() {
    // given
    let before = "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n";
    let after = "1\n2\nb\nc\n4\n5\n6\n7\n8\nd\n9\n";

    // when
    let hunks = Hunk::between(before, after).unwrap();

    // then
    assert_eq!(
        hunks,
        [hunk(2..3, 2..4), hunk(8..8, 9..10), hunk(9..10, 11..11)]
    );
}

#[test]
fn given_an_empty_text_when_compared_then_every_line_is_new() {
    // given
    let after = "1\n2\n";

    // when
    let hunks = Hunk::between("", after).unwrap();

    // then
    assert_eq!(hunks, [hunk(0..0, 0..2)]);
}

#[test]
fn given_only_other_line_ends_when_compared_then_nothing_differs() {
    // given
    let before = "1\r\n2\r\n";

    // when
    let hunks = Hunk::between(before, "1\n2\n").unwrap();

    // then
    assert_eq!(hunks, []);
}

#[test]
fn given_two_insertions_close_together_when_merged_then_they_stay_apart() {
    // given
    let hunks = vec![hunk(0..0, 0..1), hunk(2..2, 3..4)];

    // when
    let merged = Hunk::merge_close(hunks.clone());

    // then
    assert_eq!(merged, hunks);
}

#[test]
fn given_changes_close_together_when_merged_then_they_are_one() {
    // given
    let hunks = vec![
        Hunk {
            old: 0..1,
            new: 0..1,
        },
        Hunk {
            old: 3..4,
            new: 3..5,
        },
        Hunk {
            old: 7..8,
            new: 8..9,
        },
    ];

    // when
    let merged = Hunk::merge_close(hunks);

    // then
    assert_eq!(
        merged,
        [
            Hunk {
                old: 0..4,
                new: 0..5
            },
            Hunk {
                old: 7..8,
                new: 8..9
            },
        ]
    );
}
