use super::*;

#[test]
fn marks_are_taken_out_of_a_line() {
    assert_eq!(plain("a `code` and **bold** text"), "a code and bold text");
    assert_eq!(
        plain("see [the page](https://x.y/z) now"),
        "see the page now"
    );
    assert_eq!(plain("keep [brackets] alone"), "keep [brackets] alone");
}

#[test]
fn headings_bullets_and_paragraphs_become_blocks() {
    let found = blocks(
        "The first run on Windows,\nand what it turned up.\n\n### Added\n\n- One thing that is\n  long.\n- Another `thing`.\n",
    );
    assert_eq!(
        found,
        [
            Block::Paragraph("The first run on Windows, and what it turned up.".into()),
            Block::Heading("Added".into()),
            Block::Bullet("One thing that is long.".into()),
            Block::Bullet("Another thing.".into()),
        ]
    );
}

#[test]
fn a_hash_without_a_space_is_text() {
    assert_eq!(blocks("#1 pick"), [Block::Paragraph("#1 pick".into())]);
}

#[test]
fn nothing_gives_no_blocks() {
    assert!(blocks("").is_empty());
    assert!(blocks("\n  \n").is_empty());
}
