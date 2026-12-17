use super::*;
use crate::restyle::Swatch;
use zl_scene::{Command, DVec3, Expr, ObjectStyle, Origin, Property, Value};

fn object(construction: Construction) -> Object {
    Object {
        name: "X".to_string(),
        origin: Origin::Mouse,
        construction,
        style: ObjectStyle::default(),
    }
}

fn point(x: f64) -> Object {
    object(Construction::Point {
        position: Expr::Constant(Value::Vector(DVec3::new(x, 0.0, 0.0))),
    })
}

fn segment(a: ObjectId, b: ObjectId) -> Object {
    let position = |id: ObjectId| Expr::Reference {
        object: id,
        property: Property::Position,
    };
    object(Construction::Segment {
        start: position(a),
        end: position(b),
    })
}

fn number() -> Object {
    object(Construction::Number {
        value: Expr::Constant(Value::Real(1.0)),
    })
}

fn camera() -> Object {
    object(Construction::Camera {
        center: Expr::Constant(Value::Vector(DVec3::ZERO)),
        extent: Expr::Constant(Value::Real(8.0)),
    })
}

fn named(name: &str, mut object: Object) -> Object {
    object.name = name.to_string();
    object
}

fn point_on(target: ObjectId) -> Object {
    object(Construction::PointOn {
        object: target,
        parameter: Expr::Constant(Value::Real(0.5)),
    })
}

const PLAIN: Marks = Marks {
    selected: false,
    dependent: false,
    undefined: false,
};

fn colored(color: Option<zl_scene::Color>) -> Object {
    let mut object = point(0.0);
    object.style.color = color;
    object
}

#[test]
fn each_object_belongs_to_one_section() {
    let mut scene = Scene::new();
    let p = scene.add(point(0.0));
    let q = scene.add(point(1.0));
    let s = scene.add(segment(p, q));
    let n = scene.add(number());
    let c = scene.add(camera());
    assert_eq!(
        sections(&scene),
        vec![
            (Section::Parameters, vec![n]),
            (Section::Cameras, vec![c]),
            (Section::Figures, vec![q, p, s]),
        ]
    );
}

#[test]
fn figures_are_listed_from_the_front_to_the_back() {
    let mut scene = Scene::new();
    let p = scene.add(point(0.0));
    let q = scene.add(point(1.0));
    let s = scene.add(segment(p, q));
    assert_eq!(rows(&scene, Section::Figures), vec![q, p, s]);
    scene
        .apply(Command::MoveObject { id: s, index: 2 })
        .unwrap();
    assert_eq!(rows(&scene, Section::Figures), vec![s, q, p]);
}

#[test]
fn parameters_and_cameras_follow_the_creation_order() {
    let mut scene = Scene::new();
    let a = scene.add(number());
    let c = scene.add(camera());
    let b = scene.add(number());
    let d = scene.add(camera());
    assert_eq!(rows(&scene, Section::Parameters), vec![a, b]);
    assert_eq!(rows(&scene, Section::Cameras), vec![c, d]);
    assert_eq!(rows(&scene, Section::Figures), Vec::new());
}

#[test]
fn only_a_row_newly_selected_elsewhere_is_revealed() {
    let mut scene = Scene::new();
    let p = scene.add(point(0.0));
    let q = scene.add(point(1.0));
    let s = scene.add(segment(p, q));
    let sections = sections(&scene);
    let set = |ids: &[ObjectId]| ids.iter().copied().collect::<BTreeSet<ObjectId>>();
    assert_eq!(revealed(&sections, &set(&[p, s]), &set(&[])), Some(p));
    assert_eq!(revealed(&sections, &set(&[p, s]), &set(&[p])), Some(s));
    assert_eq!(revealed(&sections, &set(&[p]), &set(&[p])), None);
    assert_eq!(revealed(&sections, &set(&[p]), &set(&[p, q])), None);
}

#[test]
fn a_glyph_too_close_to_its_background_takes_the_text_color() {
    let panel = egui::Color32::from_rgb(35, 35, 35);
    let text = egui::Color32::from_rgb(216, 216, 216);
    let blue = Swatch::Blue.color();
    assert_eq!(
        glyph_color(&colored(Some(blue)), panel, text),
        egui::Color32::from_rgb(blue.r, blue.g, blue.b)
    );
    assert_eq!(
        glyph_color(&colored(Some(Swatch::Black.color())), panel, text),
        text
    );
    assert_eq!(glyph_color(&colored(None), panel, text), text);
}

#[test]
fn contrast_is_symmetric_and_starts_at_one() {
    let black = egui::Color32::BLACK;
    let white = egui::Color32::WHITE;
    assert_eq!(contrast(black, black), 1.0);
    assert_eq!(contrast(black, white), contrast(white, black));
    assert!((contrast(black, white) - 21.0).abs() < 1e-3);
}

#[test]
fn the_objects_that_depend_on_the_selection_are_marked_directly_or_not() {
    let mut scene = Scene::new();
    let p = scene.add(point(0.0));
    let q = scene.add(point(1.0));
    let s = scene.add(segment(p, q));
    let r = scene.add(point_on(s));
    let set = |ids: &[ObjectId]| ids.iter().copied().collect::<BTreeSet<ObjectId>>();
    assert_eq!(dependents(&scene, &set(&[p])), set(&[s, r]));
    assert_eq!(dependents(&scene, &set(&[s])), set(&[r]));
    assert_eq!(dependents(&scene, &set(&[p, s])), set(&[r]));
    assert_eq!(dependents(&scene, &set(&[])), set(&[]));
}

#[test]
fn an_object_without_a_value_at_the_shown_instant_is_undefined() {
    let mut scene = Scene::new();
    let n = scene.add(number());
    let p = scene.add(point(0.0));
    let wrong = scene.add(object(Construction::Point {
        position: Expr::Reference {
            object: n,
            property: Property::Position,
        },
    }));
    let undefined = undefined(&scene, &scene.evaluate(0.0));
    assert!(undefined.contains(&wrong));
    assert!(!undefined.contains(&p) && !undefined.contains(&n));
}

#[test]
fn the_help_of_a_row_names_its_dependencies_and_the_selection() {
    let mut scene = Scene::new();
    let a = scene.add(named("A", point(0.0)));
    let b = scene.add(named("B", point(1.0)));
    let s = named("[AB]", segment(a, b));
    let free = named("A", point(0.0));
    let language = Language::French;
    assert_eq!(help(&scene, &s, PLAIN, language), "Dépend de A et B");
    let dependent = Marks {
        dependent: true,
        ..PLAIN
    };
    assert_eq!(
        help(&scene, &s, dependent, language),
        "Dépend de A et B\nDépend de la sélection"
    );
    assert_eq!(help(&scene, &free, PLAIN, language), "");
}

fn rects(count: usize) -> Vec<egui::Rect> {
    (0..count)
        .map(|k| {
            let top = 24.0 * k as f32;
            egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(200.0, top + 24.0))
        })
        .collect()
}

#[test]
fn the_insertion_gap_is_the_number_of_rows_whose_middle_is_above_the_pointer() {
    let rows = rects(3);
    assert_eq!(gap(&rows, -5.0), 0);
    assert_eq!(gap(&rows, 11.0), 0);
    assert_eq!(gap(&rows, 13.0), 1);
    assert_eq!(gap(&rows, 40.0), 2);
    assert_eq!(gap(&rows, 100.0), 3);
    assert_eq!(gap(&[], 10.0), 0);
}

#[test]
fn the_list_scrolls_faster_as_the_pointer_nears_an_edge() {
    let visible = egui::Rangef::new(100.0, 300.0);
    assert_eq!(edge_speed(visible, 200.0, 20.0), 0.0);
    assert_eq!(edge_speed(visible, 110.0, 20.0), 0.5);
    assert_eq!(edge_speed(visible, 100.0, 20.0), 1.0);
    assert_eq!(edge_speed(visible, 50.0, 20.0), 1.0);
    assert_eq!(edge_speed(visible, 290.0, 20.0), -0.5);
    assert_eq!(edge_speed(visible, 300.0, 20.0), -1.0);
}

#[test]
fn a_drop_puts_the_selected_figures_at_the_gap_in_their_order() {
    let [p, q, r, s] = [0, 1, 2, 3].map(ObjectId);
    let figures = [p, q, r, s];
    let one: BTreeSet<ObjectId> = [q].into();
    assert_eq!(rearranged(&figures, &one, 0), [q, p, r, s]);
    assert_eq!(rearranged(&figures, &one, 1), figures);
    assert_eq!(rearranged(&figures, &one, 2), figures);
    assert_eq!(rearranged(&figures, &one, 3), [p, r, q, s]);
    assert_eq!(rearranged(&figures, &one, 4), [p, r, s, q]);
    let apart: BTreeSet<ObjectId> = [p, r].into();
    assert_eq!(rearranged(&figures, &apart, 2), [q, p, r, s]);
    assert_eq!(rearranged(&figures, &apart, 9), [q, s, p, r]);
}

#[test]
fn dropping_the_selection_moves_its_figures_in_one_undoable_step() {
    let mut scene = Scene::new();
    let n = scene.add(number());
    let p = scene.add(point(0.0));
    let q = scene.add(point(1.0));
    let r = scene.add(point(2.0));
    let mut document = Document::new(scene, None);
    let figures = rows(document.history.scene(), Section::Figures);
    assert_eq!(figures, vec![r, q, p]);
    document.select_many(vec![p, n], false);
    move_selection(&mut document, &figures, 0, Language::English);
    assert_eq!(document.history.scene().draw_order(), [n, q, r, p]);
    document.undo();
    assert_eq!(document.history.scene().draw_order(), [n, p, q, r]);
    let before = document.history.revision();
    move_selection(&mut document, &figures, 3, Language::English);
    assert_eq!(document.history.revision(), before);
}

#[test]
fn escape_cancels_a_drag_in_the_tree_once() {
    let mut tree = Tree {
        dragging: true,
        ..Tree::default()
    };
    assert!(tree.cancel_drag());
    assert!(!tree.cancel_drag());
}

#[test]
fn renaming_opens_on_an_existing_object_and_is_cancelled_once() {
    let mut scene = Scene::new();
    let p = scene.add(named("A_1", point(0.0)));
    let mut tree = Tree::default();
    tree.rename(&scene, ObjectId(7));
    assert!(!tree.cancel_renaming());
    tree.rename(&scene, p);
    let renaming = tree.renaming.as_ref().unwrap();
    assert_eq!(
        (renaming.id, renaming.text.as_str(), renaming.opening),
        (p, "A_1", true)
    );
    assert!(tree.cancel_renaming());
    assert!(!tree.cancel_renaming());
}

#[test]
fn a_renamed_object_keeps_everything_but_its_name_in_one_undoable_step() {
    let mut scene = Scene::new();
    let p = scene.add(named("A", point(0.0)));
    let q = scene.add(named("B", point(1.0)));
    let mut document = Document::new(scene, None);
    let before = document.history.scene().get(p).unwrap().clone();
    rename_object(&mut document, p, "alpha", Language::English);
    let after = document.history.scene().get(p).unwrap();
    assert_eq!(after.name, "alpha");
    assert_eq!(after.construction, before.construction);
    document.undo();
    assert_eq!(document.history.scene().get(p).unwrap().name, "A");
    let revision = document.history.revision();
    rename_object(&mut document, p, "A", Language::English);
    assert_eq!(document.history.revision(), revision);
    assert_eq!(document.history.scene().get(q).unwrap().name, "B");
}
