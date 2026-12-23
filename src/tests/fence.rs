use crate::utils::fence;

#[test]
fn given_code_holding_a_fence_when_fenced_then_the_outer_fence_is_longer() {
    // given
    let lines = ["```text".to_owned(), "hi".to_owned(), "```".to_owned()];

    // when
    let block = fence("notes.md", &lines);

    // then
    assert_eq!(block, "````markdown\n```text\nhi\n```\n````");
}

#[test]
fn given_rust_lines_mdbook_would_hide_when_fenced_then_they_are_escaped() {
    // given
    let lines = ["#[test]", "  # hidden", "#", "##", "a # b"].map(str::to_owned);

    // when
    let block = fence("src/lib.rs", &lines);

    // then
    assert_eq!(
        block,
        "```rust,noplayground\n#[test]\n  ## hidden\n##\n###\na # b\n```"
    );
}
