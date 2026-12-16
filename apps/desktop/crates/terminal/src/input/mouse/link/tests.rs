use super::url_at as find_url;

fn url_at(chars: &[char], at: usize) -> Option<String> {
    find_url(chars, at).map(|(_, _, url)| url)
}

/// The address under the first occurrence of `needle` in `text`.
fn find(text: &str, needle: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let at = text.find(needle).unwrap();
    url_at(&chars, text[..at].chars().count())
}

#[test]
fn finds_the_address_wherever_in_it_the_click_is() {
    let url = Some("https://example.com/a?b=1".to_owned());
    assert_eq!(find("see https://example.com/a?b=1 now", "https"), url);
    assert_eq!(find("see https://example.com/a?b=1 now", "example"), url);
    assert_eq!(find("see https://example.com/a?b=1 now", "b=1"), url);
}

#[test]
fn leaves_out_the_punctuation_around_it_but_keeps_what_it_opened() {
    let url = Some("https://example.com".to_owned());
    assert_eq!(find("go to https://example.com.", "example"), url);
    assert_eq!(find("(see https://example.com)", "example"), url);
    assert_eq!(find("<https://example.com>", "example"), url);
    assert_eq!(
        find("https://en.wikipedia.org/wiki/Rust_(language)", "wiki"),
        Some("https://en.wikipedia.org/wiki/Rust_(language)".into())
    );
}

#[test]
fn anything_that_is_not_an_address_under_the_click_is_not_one() {
    assert_eq!(find("hello world", "world"), None);
    assert_eq!(find("see https:// there", "see"), None);
    assert_eq!(find("ftp://example.com", "example"), None);
    assert_eq!(find("a https://x.io b", " https"), None); // the space
    assert_eq!(find("key=https://x.io", "key"), None); // before the scheme
}

#[test]
fn says_which_characters_the_address_covers() {
    let chars: Vec<char> = "go https://x.io. ok".chars().collect();
    assert_eq!(find_url(&chars, 6), Some((3, 15, "https://x.io".into())));
}
