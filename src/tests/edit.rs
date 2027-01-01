use crate::{
    edit::{Edit, plan},
    hunk::Hunk,
};

use std::ops::Range;

const RUNS: u64 = 5_000;
const MAX_LINES: u64 = 14;
/// Few different lines, so that most code appears more than once.
const LINES: [&str; 6] = ["", "}", "    }", "a", "ab", "    let x = 1;"];

fn hunk(old: Range<usize>, new: Range<usize>) -> Hunk {
    Hunk { old, new }
}

fn owned(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

#[test]
fn given_only_new_lines_when_planned_then_they_go_between_their_neighbours() {
    // given
    let (before, after) = ("one\ntwo\n", "one\nnew\ntwo\n");

    // when
    let edits = plan(before, after, vec![hunk(1..1, 1..2)]).unwrap();

    // then
    assert_eq!(
        edits,
        [Edit::Insert {
            line: 1,
            above: owned(&["one"]),
            new: owned(&["new"]),
            below: owned(&["two"]),
        }]
    );
}

#[test]
fn given_two_changes_when_planned_then_the_lower_one_comes_first() {
    // given
    let before = "one\n2\n3\n4\n5\nsix\n";
    let after = "ONE\nplus\n2\n3\n4\n5\nSIX\n";

    // when
    let edits = plan(before, after, vec![hunk(0..1, 0..2), hunk(5..6, 6..7)]).unwrap();

    // then
    let lines: Vec<usize> = edits.iter().map(Edit::line).collect();
    assert_eq!(lines, [6, 1]);
}

#[test]
fn given_code_that_appears_twice_when_planned_then_more_lines_are_taken_in() {
    // given
    let before = "fn a() {\n    go();\n}\nfn b() {\n    go();\n}\n";
    let after = "fn a() {\n    go();\n}\nfn b() {\n    stop();\n}\n";

    // when
    let edits = plan(before, after, vec![hunk(4..5, 4..5)]).unwrap();

    // then
    assert_eq!(
        edits,
        [Edit::Replace {
            line: 4,
            find: owned(&["fn b() {", "    go();"]),
            new: owned(&["fn b() {", "    stop();"]),
        }]
    );
}

#[test]
fn given_a_file_of_blank_lines_when_planned_then_all_of_it_is_replaced_at_once() {
    // given
    let (before, after) = ("\n", "//! Docs.\n\nmod a;\n");

    // when
    let edits = plan(before, after, vec![hunk(0..0, 0..1), hunk(1..1, 2..3)]).unwrap();

    // then
    assert_eq!(
        edits,
        [Edit::ReplaceAll {
            new: owned(&["//! Docs.", "", "mod a;"]),
        }]
    );
}

#[test]
fn given_hunks_that_miss_a_change_when_planned_then_it_is_refused() {
    // given
    let (before, after) = ("one\ntwo\n", "ONE\nTWO\n");

    // when
    let result = plan(before, after, vec![hunk(0..1, 0..1)]);

    // then
    assert!(result.is_err());
}

/// A small generator of repeatable numbers.
fn next(state: &mut u64, below: u64) -> usize {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    usize::try_from((*state >> 33) % below).unwrap()
}

#[test]
fn given_many_random_files_when_planned_then_every_edit_can_be_followed() {
    for seed in 0..RUNS {
        // given
        let mut state = seed;
        let line = |state: &mut u64| LINES[next(state, 6)];
        let (mut before, mut after, mut hunks) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..next(&mut state, MAX_LINES) {
            let (old, new) = (before.len(), after.len());
            match next(&mut state, 6) {
                0 => before.push(line(&mut state)),
                1 => after.push(line(&mut state)),
                2 => {
                    before.push(line(&mut state));
                    after.push(line(&mut state));
                }
                _ => {
                    let same = line(&mut state);
                    before.push(same);
                    after.push(same);
                    continue;
                }
            }
            hunks.push(hunk(old..before.len(), new..after.len()));
        }
        let text = |lines: &[&str]| {
            lines
                .iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>()
        };

        // when
        let edits = plan(&text(&before), &text(&after), hunks);

        // then
        assert!(edits.is_ok(), "{seed}: {before:?} {after:?} {edits:?}");
    }
}
