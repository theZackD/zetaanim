use super::*;
use glam::DVec3;
use num_complex::Complex;
use zl_scene::ObjectId;

#[test]
fn codes_come_back_to_their_language() {
    for language in Language::ALL {
        assert_eq!(
            Language::from_code(language.code()),
            Some(language),
            "{language:?}"
        );
    }
}

#[test]
fn system_locales_are_read_by_their_language_part() {
    assert_eq!(Language::from_code("fr-FR"), Some(Language::French));
    assert_eq!(Language::from_code("fr_CA"), Some(Language::French));
    assert_eq!(Language::from_code("en-GB"), Some(Language::English));
    assert_eq!(Language::from_code("FR"), Some(Language::French));
    assert_eq!(Language::from_code("de-DE"), None);
    assert_eq!(Language::from_code(""), None);
}

#[test]
fn the_saved_choice_comes_first_then_the_system_then_english() {
    assert_eq!(
        Language::initial(Some("en"), Some("fr-FR")),
        Language::English
    );
    assert_eq!(Language::initial(None, Some("fr-FR")), Language::French);
    assert_eq!(
        Language::initial(Some("de"), Some("fr-FR")),
        Language::French
    );
    assert_eq!(Language::initial(None, Some("de-DE")), Language::English);
    assert_eq!(Language::initial(None, None), Language::English);
}

#[test]
fn numbers_use_the_decimal_separator_of_the_language() {
    assert_eq!(Language::English.number(12.566), "12.57");
    assert_eq!(Language::French.number(12.566), "12,57");
    assert_eq!(Language::English.fixed(3.0, 2), "3.00");
    assert_eq!(Language::French.fixed(2.5, 1), "2,5");
}

#[test]
fn numbers_drop_useless_zeros() {
    for language in Language::ALL {
        assert_eq!(language.number(10.0), "10", "{language:?}");
        assert_eq!(language.number(-0.001), "0", "{language:?}");
    }
    assert_eq!(Language::French.number(2.5), "2,5");
    assert_eq!(Language::French.number(-1.25), "-1,25");
}

#[test]
fn real_values_use_the_number_format() {
    assert_eq!(Language::French.value(&Value::Real(4.0)), "4");
    assert_eq!(Language::French.value(&Value::Real(12.566)), "12,57");
    assert_eq!(Language::English.value(&Value::Real(12.566)), "12.57");
}

#[test]
fn complex_values_show_the_sign_of_the_imaginary_part() {
    assert_eq!(
        Language::French.value(&Value::Complex(Complex::new(1.0, 2.0))),
        "1 + 2 i"
    );
    assert_eq!(
        Language::French.value(&Value::Complex(Complex::new(1.0, -2.0))),
        "1 − 2 i"
    );
}

#[test]
fn vectors_show_z_only_when_it_is_not_zero() {
    assert_eq!(
        Language::French.value(&Value::Vector(DVec3::new(1.5, -2.0, 0.0))),
        "(1,5 ; -2)"
    );
    assert_eq!(
        Language::French.value(&Value::Vector(DVec3::new(1.0, 2.0, 3.0))),
        "(1 ; 2 ; 3)"
    );
}

#[test]
fn vector_coordinates_never_share_the_decimal_separator() {
    assert_eq!(
        Language::English.value(&Value::Vector(DVec3::new(1.5, -2.0, 0.0))),
        "(1.5, -2)"
    );
    assert_eq!(
        Language::English.value(&Value::Vector(DVec3::new(1.0, 2.0, 3.0))),
        "(1, 2, 3)"
    );
}

#[test]
fn easings_with_a_parameter_show_it() {
    assert_eq!(Language::French.easing(Easing::Linear), "Linéaire");
    assert_eq!(
        Language::French.easing(Easing::InOutBounce),
        "Rebond : entrée et sortie"
    );
    assert_eq!(
        Language::French.easing(Easing::ThereAndBackPause { pause_ratio: 0.3 }),
        "Aller-retour avec pause (30 %)"
    );
    assert_eq!(
        Language::English.easing(Easing::ThereAndBackPause { pause_ratio: 0.3 }),
        "There and back with pause (30%)"
    );
    assert_eq!(
        Language::French.easing(Easing::Wiggle { wiggles: 3.0 }),
        "Tremblement (3 fois)"
    );
    assert_eq!(
        Language::English.easing(Easing::Wiggle { wiggles: 3.0 }),
        "Wiggle (3 times)"
    );
}

#[test]
fn a_single_wiggle_is_singular_in_english() {
    assert_eq!(
        Language::English.easing(Easing::Wiggle { wiggles: 1.0 }),
        "Wiggle (1 time)"
    );
    assert_eq!(
        Language::English.easing(Easing::Wiggle { wiggles: 1.001 }),
        "Wiggle (1 time)"
    );
    assert_eq!(
        Language::English.easing(Easing::Wiggle { wiggles: 1.5 }),
        "Wiggle (1.5 times)"
    );
}

#[test]
fn canvas_settings_follow_the_language() {
    assert_eq!(Language::French.canvas(), "Canevas");
    assert_eq!(Language::English.background(), "Background");
    assert_eq!(Language::French.foreground(), "Avant-plan");
    assert_eq!(
        Language::French.canvas_format(CanvasFormat::Square),
        "Carré"
    );
    assert_eq!(
        Language::English.canvas_format(CanvasFormat::Classic),
        "Classic"
    );
}

#[test]
fn the_file_menu_follows_the_language() {
    assert_eq!(Language::French.file(), "Fichier");
    assert_eq!(Language::English.save_as(), "Save As…");
    assert_eq!(Language::French.open(), "Ouvrir…");
    assert_eq!(
        Language::French.unsaved_changes(),
        "Modifications non enregistrées"
    );
}

#[test]
fn file_alerts_follow_the_language() {
    assert_eq!(
        Language::French.save_changes("cercle.zl"),
        "Enregistrer les modifications de « cercle.zl » ?"
    );
    assert_eq!(
        Language::English.cannot_open("cercle.zl"),
        "“cercle.zl” could not be opened."
    );
    assert_eq!(
        Language::French.open_failure(FileProblem::Invalid),
        "Ce fichier est abîmé."
    );
    assert_eq!(
        Language::English.save_failure(FileProblem::DiskFull),
        "The disk is full."
    );
    assert_eq!(
        Language::French.save_failure(FileProblem::Unexpected),
        "Une erreur inattendue s'est produite."
    );
}

#[test]
fn a_file_from_a_newer_version_says_so() {
    let error = zl_scene::Scene::from_zl("(version: 99)").unwrap_err();
    assert_eq!(
        Language::French.open_failure(FileProblem::of(error.kind())),
        "Ce fichier vient d'une version plus récente de ZetaAnim : mettez ZetaAnim à jour pour l'ouvrir."
    );
    assert_eq!(
        Language::English.open_failure(FileProblem::of(error.kind())),
        "This file comes from a newer version of ZetaAnim. Update ZetaAnim to open it."
    );
}

#[test]
fn undo_and_redo_follow_the_language() {
    assert_eq!(Language::English.undo(), "Undo");
    assert_eq!(Language::French.undo(), "Annuler");
    assert_eq!(Language::English.redo(), "Redo");
    assert_eq!(Language::French.redo(), "Rétablir");
}

#[test]
fn tools_follow_the_language() {
    assert_eq!(Language::French.tool(Tool::Select), "Sélection");
    assert_eq!(Language::English.tool(Tool::Circle), "Circle");
    assert_eq!(
        Language::French.tool_help(Tool::Point),
        "Clic : placer un point"
    );
    assert_eq!(
        Language::English.tool_help(Tool::Segment),
        "Click: first point, then second point · Esc: cancel"
    );
}

#[test]
fn creation_alerts_follow_the_language() {
    assert_eq!(
        Language::French.cannot_create(),
        "Impossible de créer l'objet."
    );
    assert_eq!(
        Language::English.command_failure(&CommandError::IdsExhausted),
        "This scene has no number left for a new object."
    );
    assert_eq!(
        Language::French.command_failure(&CommandError::TooDeep(ObjectId(3))),
        "Une erreur inattendue s'est produite."
    );
}

#[test]
fn step_texts_follow_the_language() {
    assert_eq!(Language::English.step_of(2, 5), "Step 2 of 5");
    assert_eq!(Language::French.step_of(2, 5), "Étape 2 sur 5");
    assert_eq!(Language::English.after(0.5), "after 0.5 s");
    assert_eq!(Language::French.after(0.5), "après 0,5 s");
}

#[test]
fn animated_properties_are_named_in_each_language() {
    assert_eq!(
        Language::French.property(Property::Parameter),
        Some("paramètre")
    );
    assert_eq!(
        Language::English.property(Property::Parameter),
        Some("parameter")
    );
    assert_eq!(Language::French.property(Property::Radius), Some("rayon"));
    assert_eq!(Language::French.property(Property::Value), None);
}

#[test]
fn the_point_on_an_object_tool_is_named_in_each_language() {
    assert_eq!(Language::French.tool(Tool::PointOn), "Point sur un objet");
    assert_eq!(Language::English.tool(Tool::PointOn), "Point on object");
    assert_eq!(
        Language::French.tool_help(Tool::PointOn),
        "Clic sur un segment, un cercle ou une courbe : y placer un point"
    );
}

#[test]
fn the_selection_tool_explains_its_gestures() {
    assert_eq!(
        Language::French.tool_help(Tool::Select),
        "Clic : sélectionner (recliquer : l'objet en dessous) · Maj + clic : ajouter ou retirer · ⌫ : supprimer"
    );
    assert_eq!(
        Language::English.cannot_delete(),
        "The selection could not be deleted."
    );
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn objects_are_described_by_their_kind() {
    use zl_scene::{Construction, Expr, ObjectId, Value};
    let free = Construction::Point {
        position: Expr::Constant(Value::Vector(DVec3::ZERO)),
    };
    let dependent = Construction::Point {
        position: Expr::Reference {
            object: ObjectId(0),
            property: Property::Position,
        },
    };
    assert_eq!(Language::French.kind(&free), "point libre");
    assert_eq!(Language::French.kind(&dependent), "point");
    assert_eq!(Language::English.kind(&free), "free point");
    let on = Construction::PointOn {
        object: ObjectId(0),
        parameter: Expr::Constant(Value::Real(0.5)),
    };
    assert_eq!(Language::French.kind(&on), "point sur un objet");
}

#[test]
fn lists_of_names_read_naturally_and_stop_after_five() {
    let french = Language::French;
    assert_eq!(french.list(&names(&[])), "");
    assert_eq!(french.list(&names(&["c1"])), "c1");
    assert_eq!(french.list(&names(&["c1", "c2"])), "c1 et c2");
    assert_eq!(french.list(&names(&["c1", "c2", "c3"])), "c1, c2 et c3");
    assert_eq!(
        french.list(&names(&["a", "b", "c", "d", "e", "f"])),
        "a, b, c, d, e et 1 autre"
    );
    assert_eq!(
        Language::English.list(&names(&["a", "b", "c", "d", "e", "f", "g"])),
        "a, b, c, d, e and 2 others"
    );
}

#[test]
fn a_cascading_deletion_names_what_it_takes() {
    assert_eq!(
        Language::French.also_deletes(&names(&["A"]), &names(&["c1", "c2"])),
        "Supprimer A supprime aussi c1 et c2."
    );
    assert_eq!(
        Language::English.also_deletes(&names(&["A", "B"]), &names(&["[AB]"])),
        "Deleting A and B also deletes [AB]."
    );
}

#[test]
fn reorder_actions_follow_the_language() {
    assert_eq!(Language::French.reorder(Reorder::Front), "Premier plan");
    assert_eq!(Language::French.reorder(Reorder::Backward), "Reculer");
    assert_eq!(Language::English.reorder(Reorder::Back), "Send to Back");
    assert_eq!(Language::English.reorder(Reorder::Forward), "Bring Forward");
}

#[test]
fn style_settings_follow_the_language() {
    assert_eq!(
        Language::French.objects_selected(3),
        "3 objets sélectionnés"
    );
    assert_eq!(Language::English.objects_selected(2), "2 objects selected");
    assert_eq!(Language::French.line_style(LineStyle::Dashed), "Tirets");
    assert_eq!(Language::English.line_style(LineStyle::Dotted), "Dotted");
    assert_eq!(Language::French.swatch(Swatch::Purple), "Violet");
    assert_eq!(Language::French.mixed(), "mixte");
}

#[test]
fn scene_panel_follows_the_language() {
    assert_eq!(Language::French.section(Section::Parameters), "Paramètres");
    assert_eq!(Language::English.section(Section::Cameras), "Camera");
    assert_eq!(Language::French.section(Section::Figures), "Figures");
    assert_eq!(Language::French.select_all(), "Tout sélectionner");
    assert_eq!(Language::English.no_objects(), "No objects yet");
    let names = ["A".to_string(), "B".to_string()];
    assert_eq!(Language::French.depends_on(&names), "Dépend de A et B");
    assert_eq!(Language::English.depends_on(&names[..1]), "Depends on A");
    assert_eq!(
        Language::French.depends_on_selection(),
        "Dépend de la sélection"
    );
}

#[test]
fn every_name_error_has_its_own_message_in_each_language() {
    use zl_scene::NameError;
    for language in [Language::English, Language::French] {
        let messages: std::collections::BTreeSet<&str> =
            [NameError::Malformed, NameError::Reserved, NameError::Taken]
                .into_iter()
                .map(|error| language.name_error(error))
                .collect();
        assert_eq!(messages.len(), 3);
    }
    assert_eq!(
        Language::French.name_error(NameError::Taken),
        "Un autre objet porte déjà ce nom."
    );
}

#[test]
fn field_labels_name_the_bound_variable_of_graphs_and_curves() {
    assert_eq!(Language::French.field(Field::Radius, ""), "Rayon");
    assert_eq!(Language::English.field(Field::Value, ""), "Value");
    assert_eq!(Language::French.field(Field::Function, "x"), "f(x)");
    assert_eq!(Language::French.field(Field::From, "s"), "De s =");
    assert_eq!(Language::English.field(Field::To, "θ"), "To θ =");
}
