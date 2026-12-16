use super::*;

#[test]
fn a_name_becomes_a_safe_file_name() {
    assert_eq!(file_stem("My Theme!"), "my-theme");
    assert_eq!(file_stem("  Catppuccin  Mocha "), "catppuccin-mocha");
    assert_eq!(file_stem("../etc/passwd"), "etc-passwd");
    assert_eq!(file_stem("***"), "");
}

#[test]
fn a_scheme_cannot_take_the_name_of_a_built_in_one_or_no_name() {
    let mut scheme = builtin::dark();
    assert_eq!(save(&scheme), Err(SaveError::Builtin));
    scheme.name = " ! ".into();
    assert_eq!(save(&scheme), Err(SaveError::Empty));
}
