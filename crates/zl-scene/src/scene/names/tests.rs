use super::*;

fn taken(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn point_names_go_through_the_alphabet_then_add_a_subscript() {
    assert_eq!(point_name(0), "A");
    assert_eq!(point_name(25), "Z");
    assert_eq!(point_name(26), "A_1");
    assert_eq!(point_name(51), "Z_1");
    assert_eq!(point_name(52), "A_2");
}

#[test]
fn a_segment_is_named_after_its_ends_then_numbered() {
    assert_eq!(segment_name("A", "B", 0), "[AB]");
    assert_eq!(segment_name("A", "B", 1), "[AB]2");
    assert_eq!(segment_name("A_1", "B", 2), "[A_1B]3");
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
fn after_z_comes_a_with_subscript_one() {
    let letters: Vec<String> = (0..26).map(point_name).collect();
    let mut names: BTreeSet<String> = letters.into_iter().collect();
    assert_eq!(first_free(&names, point_name), "A_1");
    names.insert("A_1".to_string());
    assert_eq!(first_free(&names, point_name), "B_1");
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

#[test]
fn a_simple_name_is_a_word_then_digits_primes_and_a_subscript() {
    for name in [
        "A", "a", "merge", "c1", "A1", "A'", "A''", "A_1", "A_12", "A'_1", "u_n", "A_max",
        "c1'_n2", "alpha", "Delta", "alphabet", "alpha_2", "x_1", "P_i", "pi_1", "sinus",
    ] {
        assert!(is_valid_name(name), "{name}");
    }
}

#[test]
fn a_name_that_is_not_ascii_letters_digits_primes_and_a_subscript_is_invalid() {
    for name in [
        "", "x axis", "a = BC", "1/x", "1A", "_A", "A_", "A__1", "A_1_2", "A_1'", "A'1", "A^2",
        "A-B", "α", "é", "A₁", "A′", "'A",
    ] {
        assert!(!is_valid_name(name), "{name}");
    }
}

#[test]
fn reserved_words_are_not_names() {
    for name in [
        "pi",
        "e",
        "i",
        "x",
        "y",
        "t",
        "sin",
        "sqrt",
        "atan2",
        "log10",
        "max",
        "radius",
        "parameter",
        "time",
        "tocomplex",
        "topoint",
    ] {
        assert!(!is_valid_name(name), "{name}");
    }
    for name in ["x_1", "time_1", "t'", "times", "point", "complex"] {
        assert!(is_valid_name(name), "{name}");
    }
}

#[test]
fn a_name_in_brackets_is_two_points_then_a_number() {
    for name in [
        "[AB]",
        "[AB]2",
        "[AB]12",
        "[BA]",
        "[A_1B]3",
        "[A'B']",
        "[A1B1]",
        "[A_nB]",
        "[alphabeta]",
        "[alphab]",
        "[mu]",
        "[Pi]",
        "[ex]",
        "[Delta_1A'']",
    ] {
        assert!(is_valid_name(name), "{name}");
    }
    for name in [
        "[]",
        "[A]",
        "[ABC]",
        "[AB",
        "AB]",
        "[AB]x",
        "[AB]_2",
        "[AB]'",
        "[[AB]]",
        "[A B]",
        "[targetnucleus]",
        "[AlphaB]",
        "[A_B]",
        "[αβ]",
    ] {
        assert!(!is_valid_name(name), "{name}");
    }
}

#[test]
fn automatic_names_are_valid() {
    for index in 0..100 {
        assert!(is_valid_name(&point_name(index)), "{}", point_name(index));
        assert!(is_valid_name(&circle_name(index)), "{}", circle_name(index));
        assert!(is_valid_name(&plain_segment_name(index)));
        let segment = segment_name(&point_name(index), &point_name(index + 7), index);
        assert!(is_valid_name(&segment), "{segment}");
    }
}

fn shown(name: &str) -> Vec<(String, bool)> {
    name_pieces(name)
        .into_iter()
        .map(|piece| (piece.text, piece.subscript))
        .collect()
}

fn pieces_of(list: &[(&str, bool)]) -> Vec<(String, bool)> {
    list.iter()
        .map(|(text, subscript)| (text.to_string(), *subscript))
        .collect()
}

#[test]
fn a_name_is_shown_with_symbols_primes_and_a_subscript() {
    assert_eq!(shown("A"), pieces_of(&[("A", false)]));
    assert_eq!(shown("merge"), pieces_of(&[("merge", false)]));
    assert_eq!(shown("A_1"), pieces_of(&[("A", false), ("1", true)]));
    assert_eq!(shown("A'_1"), pieces_of(&[("A′", false), ("1", true)]));
    assert_eq!(shown("A''"), pieces_of(&[("A″", false)]));
    assert_eq!(shown("A'''"), pieces_of(&[("A″′", false)]));
    assert_eq!(shown("alpha"), pieces_of(&[("α", false)]));
    assert_eq!(shown("Delta2'"), pieces_of(&[("Δ2′", false)]));
    assert_eq!(shown("u_n"), pieces_of(&[("u", false), ("n", true)]));
    assert_eq!(shown("u_alpha"), pieces_of(&[("u", false), ("α", true)]));
    assert_eq!(shown("A_max"), pieces_of(&[("A", false), ("max", true)]));
    assert_eq!(shown("alphabet"), pieces_of(&[("alphabet", false)]));
    assert_eq!(shown("Alpha"), pieces_of(&[("Alpha", false)]));
}

#[test]
fn a_name_in_brackets_is_shown_point_by_point() {
    assert_eq!(shown("[AB]"), pieces_of(&[("[AB]", false)]));
    assert_eq!(shown("[AB]2"), pieces_of(&[("[AB]2", false)]));
    assert_eq!(
        shown("[A_1B']3"),
        pieces_of(&[("[A", false), ("1", true), ("B′]3", false)])
    );
    assert_eq!(
        shown("[A_1B_2]"),
        pieces_of(&[
            ("[A", false),
            ("1", true),
            ("B", false),
            ("2", true),
            ("]", false)
        ])
    );
    assert_eq!(shown("[alphab]"), pieces_of(&[("[αb]", false)]));
    assert_eq!(shown("[mu]"), pieces_of(&[("[mu]", false)]));
}

#[test]
fn an_invalid_name_is_shown_as_it_is_written() {
    for name in ["x axis", "a = BC", "A_", "[ABC]", "α_1"] {
        assert_eq!(shown(name), pieces_of(&[(name, false)]), "{name}");
    }
    assert_eq!(shown("sin"), pieces_of(&[("sin", false)]));
    assert_eq!(shown("pi"), pieces_of(&[("π", false)]));
}

fn number(name: &str) -> Object {
    Object {
        name: name.to_string(),
        origin: crate::Origin::Mouse,
        construction: crate::Construction::Number {
            value: crate::Expr::Constant(crate::Value::Real(1.0)),
        },
        style: crate::ObjectStyle::default(),
    }
}

#[test]
fn a_new_name_is_checked_against_the_rule_and_the_other_objects() {
    let mut scene = Scene::new();
    let a = scene.add(number("a"));
    let b = scene.add(number("b"));
    assert_eq!(scene.check_name(a, "a"), Ok(()));
    assert_eq!(scene.check_name(a, "alpha_1"), Ok(()));
    assert_eq!(scene.check_name(a, "b"), Err(NameError::Taken));
    assert_eq!(scene.check_name(b, "x axis"), Err(NameError::Malformed));
    assert_eq!(scene.check_name(b, ""), Err(NameError::Malformed));
    assert_eq!(scene.check_name(b, "sin"), Err(NameError::Reserved));
}

#[test]
fn renaming_replaces_only_the_name_and_skips_an_unchanged_one() {
    let mut scene = Scene::new();
    let a = scene.add(number("a"));
    assert_eq!(scene.renaming(a, "a"), None);
    assert_eq!(scene.renaming(ObjectId(9), "b"), None);
    let Some(Command::ReplaceObject { id, object }) = scene.renaming(a, "alpha") else {
        panic!("expected a replacement");
    };
    assert_eq!(id, a);
    assert_eq!(*object, number("alpha"));
}

#[test]
fn greek_letters_typed_or_pasted_become_their_names() {
    assert_eq!(typed_name("  α "), "alpha");
    assert_eq!(typed_name("u_β"), "u_beta");
    assert_eq!(typed_name("ΔABC"), "DeltaABC");
    assert_eq!(typed_name("Α"), "Α");
    assert_eq!(typed_name("A'_1"), "A'_1");
}

fn point(name: &str) -> Object {
    Object {
        construction: crate::Construction::Point {
            position: crate::Expr::Constant(crate::Value::Vector(glam::DVec3::ZERO)),
        },
        ..number(name)
    }
}

fn segment(name: &str, start: ObjectId, end: ObjectId) -> Object {
    let position = |object| crate::Expr::Reference {
        object,
        property: crate::Property::Position,
    };
    Object {
        construction: crate::Construction::Segment {
            start: position(start),
            end: position(end),
        },
        ..number(name)
    }
}

fn names_after(scene: &Scene, id: ObjectId, name: &str) -> Vec<String> {
    let mut history = crate::History::new(scene.clone());
    let command = history.scene().renaming(id, name).unwrap();
    history.execute(command).unwrap();
    history
        .scene()
        .draw_order()
        .iter()
        .map(|id| history.scene().get(*id).unwrap().name.clone())
        .collect()
}

#[test]
fn segments_that_keep_their_automatic_name_follow_a_renamed_end() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let c = scene.add(point("C"));
    scene.add(segment("[AB]", a, b));
    scene.add(segment("[AB]2", a, b));
    scene.add(segment("[BA]", b, a));
    scene.add(segment("side", a, c));
    scene.add(segment("[BC]", b, c));
    let names = names_after(&scene, a, "P_1");
    let mut sorted = names.clone();
    sorted.sort();
    let mut expected = [
        "P_1", "B", "C", "[P_1B]", "[P_1B]2", "[BP_1]", "side", "[BC]",
    ]
    .map(String::from)
    .to_vec();
    expected.sort();
    assert_eq!(sorted, expected);
}

#[test]
fn a_following_segment_takes_the_next_free_number() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let ab = scene.add(segment("[AB]", a, b));
    scene.add(number("[PB]"));
    let mut history = crate::History::new(scene);
    let command = history.scene().renaming(a, "P").unwrap();
    history.execute(command).unwrap();
    assert_eq!(history.scene().get(ab).unwrap().name, "[PB]2");
}

#[test]
fn a_segment_follows_an_end_named_by_a_word_and_back() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let ab = scene.add(segment("[AB]", a, b));
    let mut history = crate::History::new(scene);
    let command = history.scene().renaming(a, "target").unwrap();
    history.execute(command).unwrap();
    assert_eq!(history.scene().get(ab).unwrap().name, "s1");
    let command = history.scene().renaming(a, "A").unwrap();
    history.execute(command).unwrap();
    assert_eq!(history.scene().get(ab).unwrap().name, "[AB]");
}

#[test]
fn renaming_a_point_and_its_segments_is_undone_at_once() {
    let mut scene = Scene::new();
    let a = scene.add(point("A"));
    let b = scene.add(point("B"));
    let ab = scene.add(segment("[AB]", a, b));
    let before = scene.clone();
    let mut history = crate::History::new(scene);
    let command = history.scene().renaming(a, "alpha").unwrap();
    assert!(matches!(command, Command::Group(_)));
    history.execute(command).unwrap();
    assert_eq!(history.scene().get(ab).unwrap().name, "[alphaB]");
    history.undo();
    assert_eq!(*history.scene(), before);
}

#[test]
fn only_an_automatic_name_of_the_current_ends_follows() {
    for name in ["[AB]1", "[AB]02", "[BA ]", "[AC]", "s1", "AB"] {
        assert_eq!(automatic_index(name, "A", "B"), None, "{name}");
    }
    assert_eq!(automatic_index("[AB]", "A", "B"), Some(0));
    assert_eq!(automatic_index("[AB]3", "A", "B"), Some(2));
    assert_eq!(automatic_index("s2", "target", "B"), Some(1));
    assert_eq!(automatic_index("s0", "target", "B"), None);
}
