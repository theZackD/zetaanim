use super::*;

fn taken(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn point_names_go_through_the_alphabet_then_add_an_index() {
    assert_eq!(point_name(0), "A");
    assert_eq!(point_name(25), "Z");
    assert_eq!(point_name(26), "A1");
    assert_eq!(point_name(51), "Z1");
    assert_eq!(point_name(52), "A2");
}

#[test]
fn a_segment_is_named_after_its_ends_then_numbered() {
    assert_eq!(segment_name("A", "B", 0), "[AB]");
    assert_eq!(segment_name("A", "B", 1), "[AB]2");
    assert_eq!(segment_name("A1", "B", 2), "[A1B]3");
}

#[test]
fn circles_are_numbered_from_one() {
    assert_eq!(circle_name(0), "c1");
    assert_eq!(circle_name(9), "c10");
}

#[test]
fn the_first_free_name_fills_the_gaps() {
    assert_eq!(first_free(&taken(&[]), point_name), "A");
    assert_eq!(first_free(&taken(&["A", "B"]), point_name), "C");
    assert_eq!(first_free(&taken(&["A", "C"]), point_name), "B");
    assert_eq!(first_free(&taken(&["c1"]), circle_name), "c2");
}

#[test]
fn after_z_comes_a1() {
    let letters: Vec<String> = (0..26).map(point_name).collect();
    let mut names: BTreeSet<String> = letters.into_iter().collect();
    assert_eq!(first_free(&names, point_name), "A1");
    names.insert("A1".to_string());
    assert_eq!(first_free(&names, point_name), "B1");
}

#[test]
fn a_second_segment_between_the_same_points_is_numbered() {
    let names = taken(&["[AB]"]);
    assert_eq!(
        first_free(&names, |index| segment_name("A", "B", index)),
        "[AB]2"
    );
    assert_eq!(
        first_free(&names, |index| segment_name("B", "A", index)),
        "[BA]"
    );
}
