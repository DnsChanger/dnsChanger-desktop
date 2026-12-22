mod common;

#[test]
fn methods_are_separated_by_a_blank_line() {
    assert_eq!(common::crowded_items(".."), Vec::<String>::new());
}

#[test]
fn style_check_catches_packed_methods() {
    assert!(common::has_crowded_item("    }\n    fn next() {}\n"));
}
