use crate::fields::Field;
use crate::file_menu::FileProblem;
use crate::panels::Panel;
use crate::panels::scene::Section;
use crate::restyle::Swatch;
use crate::tools::Tool;
use zl_scene::{
    CanvasFormat, CommandError, Construction, Easing, Expr, LineStyle, NameError, Property,
    Reorder, Value,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    English,
    French,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::French];

    pub fn initial(saved: Option<&str>, system: Option<&str>) -> Language {
        let saved = saved.and_then(Language::from_code);
        let system = system.and_then(Language::from_code);
        saved.or(system).unwrap_or(Language::English)
    }

    pub fn from_code(code: &str) -> Option<Language> {
        let primary = code.split(['-', '_']).next()?;
        Language::ALL
            .into_iter()
            .find(|language| primary.eq_ignore_ascii_case(language.code()))
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::French => "Français",
        }
    }

    pub fn panel(self, panel: Panel) -> &'static str {
        match self {
            Language::English => match panel {
                Panel::Scene => "Scene",
                Panel::Viewport => "Preview",
                Panel::Inspector => "Inspector",
                Panel::Timeline => "Timeline",
            },
            Language::French => match panel {
                Panel::Scene => "Scène",
                Panel::Viewport => "Aperçu",
                Panel::Inspector => "Inspecteur",
                Panel::Timeline => "Timeline",
            },
        }
    }

    pub fn untitled(self) -> &'static str {
        match self {
            Language::English => "Untitled",
            Language::French => "Sans titre",
        }
    }

    pub fn canvas(self) -> &'static str {
        match self {
            Language::English => "Canvas",
            Language::French => "Canevas",
        }
    }

    pub fn format(self) -> &'static str {
        match self {
            Language::English => "Format",
            Language::French => "Format",
        }
    }

    pub fn canvas_format(self, format: CanvasFormat) -> &'static str {
        match self {
            Language::English => match format {
                CanvasFormat::Landscape => "Landscape",
                CanvasFormat::Portrait => "Portrait",
                CanvasFormat::Classic => "Classic",
                CanvasFormat::Square => "Square",
            },
            Language::French => match format {
                CanvasFormat::Landscape => "Paysage",
                CanvasFormat::Portrait => "Portrait",
                CanvasFormat::Classic => "Classique",
                CanvasFormat::Square => "Carré",
            },
        }
    }

    pub fn background(self) -> &'static str {
        match self {
            Language::English => "Background",
            Language::French => "Fond",
        }
    }

    pub fn foreground(self) -> &'static str {
        match self {
            Language::English => "Foreground",
            Language::French => "Avant-plan",
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Language::English => "File",
            Language::French => "Fichier",
        }
    }

    pub fn new_document(self) -> &'static str {
        match self {
            Language::English => "New",
            Language::French => "Nouveau",
        }
    }

    pub fn open(self) -> &'static str {
        match self {
            Language::English => "Open…",
            Language::French => "Ouvrir…",
        }
    }

    pub fn save(self) -> &'static str {
        match self {
            Language::English => "Save",
            Language::French => "Enregistrer",
        }
    }

    pub fn save_as(self) -> &'static str {
        match self {
            Language::English => "Save As…",
            Language::French => "Enregistrer sous…",
        }
    }

    pub fn scene_files(self) -> &'static str {
        match self {
            Language::English => "ZetaAnim scene",
            Language::French => "Scène ZetaAnim",
        }
    }

    pub fn dont_save(self) -> &'static str {
        match self {
            Language::English => "Don't Save",
            Language::French => "Ne pas enregistrer",
        }
    }

    pub fn cancel(self) -> &'static str {
        match self {
            Language::English => "Cancel",
            Language::French => "Annuler",
        }
    }

    pub fn save_changes(self, name: &str) -> String {
        match self {
            Language::English => format!("Do you want to save the changes made to “{name}”?"),
            Language::French => format!("Enregistrer les modifications de « {name} » ?"),
        }
    }

    pub fn changes_will_be_lost(self) -> &'static str {
        match self {
            Language::English => "Your changes will be lost if you don't save them.",
            Language::French => "Sinon, elles seront perdues.",
        }
    }

    pub fn cannot_open(self, name: &str) -> String {
        match self {
            Language::English => format!("“{name}” could not be opened."),
            Language::French => format!("Impossible d'ouvrir « {name} »."),
        }
    }

    pub fn cannot_save(self, name: &str) -> String {
        match self {
            Language::English => format!("“{name}” could not be saved."),
            Language::French => format!("Impossible d'enregistrer « {name} »."),
        }
    }

    pub fn open_failure(self, problem: FileProblem) -> &'static str {
        match self {
            Language::English => match problem {
                FileProblem::Missing => "The file cannot be found.",
                FileProblem::Denied => "You don't have permission to read this file.",
                FileProblem::Invalid => "This file is damaged.",
                FileProblem::Newer => {
                    "This file comes from a newer version of ZetaAnim. Update ZetaAnim to open it."
                }
                FileProblem::DiskFull | FileProblem::Unexpected => "An unexpected error occurred.",
            },
            Language::French => match problem {
                FileProblem::Missing => "Le fichier est introuvable.",
                FileProblem::Denied => "Vous n'avez pas l'autorisation de lire ce fichier.",
                FileProblem::Invalid => "Ce fichier est abîmé.",
                FileProblem::Newer => {
                    "Ce fichier vient d'une version plus récente de ZetaAnim : mettez ZetaAnim à jour pour l'ouvrir."
                }
                FileProblem::DiskFull | FileProblem::Unexpected => {
                    "Une erreur inattendue s'est produite."
                }
            },
        }
    }

    pub fn save_failure(self, problem: FileProblem) -> &'static str {
        match self {
            Language::English => match problem {
                FileProblem::Missing => "The chosen folder cannot be found.",
                FileProblem::Denied => "You don't have permission to write in this folder.",
                FileProblem::DiskFull => "The disk is full.",
                FileProblem::Invalid => "This scene cannot be written to a file.",
                FileProblem::Newer | FileProblem::Unexpected => "An unexpected error occurred.",
            },
            Language::French => match problem {
                FileProblem::Missing => "Le dossier choisi est introuvable.",
                FileProblem::Denied => "Vous n'avez pas l'autorisation d'écrire dans ce dossier.",
                FileProblem::DiskFull => "Le disque est plein.",
                FileProblem::Invalid => "Cette scène ne peut pas être écrite dans un fichier.",
                FileProblem::Newer | FileProblem::Unexpected => {
                    "Une erreur inattendue s'est produite."
                }
            },
        }
    }

    pub fn saved(self) -> &'static str {
        match self {
            Language::English => "Saved",
            Language::French => "Enregistré",
        }
    }

    pub fn unsaved_changes(self) -> &'static str {
        match self {
            Language::English => "Unsaved changes",
            Language::French => "Modifications non enregistrées",
        }
    }

    pub fn undo(self) -> &'static str {
        match self {
            Language::English => "Undo",
            Language::French => "Annuler",
        }
    }

    pub fn redo(self) -> &'static str {
        match self {
            Language::English => "Redo",
            Language::French => "Rétablir",
        }
    }

    pub fn tool(self, tool: Tool) -> &'static str {
        match self {
            Language::English => match tool {
                Tool::Select => "Select",
                Tool::Point => "Point",
                Tool::Segment => "Segment",
                Tool::Circle => "Circle",
                Tool::PointOn => "Point on object",
            },
            Language::French => match tool {
                Tool::Select => "Sélection",
                Tool::Point => "Point",
                Tool::Segment => "Segment",
                Tool::Circle => "Cercle",
                Tool::PointOn => "Point sur un objet",
            },
        }
    }

    pub fn tool_help(self, tool: Tool) -> &'static str {
        match self {
            Language::English => match tool {
                Tool::Select => {
                    "Click: select (click again: the object below) · Shift + click: add or remove · ⌫: delete"
                }
                Tool::Point => "Click: place a point",
                Tool::Segment => "Click: first point, then second point · Esc: cancel",
                Tool::Circle => "Click: center, then a point on the circle · Esc: cancel",
                Tool::PointOn => "Click a segment, a circle or a curve: place a point on it",
            },
            Language::French => match tool {
                Tool::Select => {
                    "Clic : sélectionner (recliquer : l'objet en dessous) · Maj + clic : ajouter ou retirer · ⌫ : supprimer"
                }
                Tool::Point => "Clic : placer un point",
                Tool::Segment => "Clic : premier point, puis second point · Échap : annuler",
                Tool::Circle => "Clic : centre, puis un point du cercle · Échap : annuler",
                Tool::PointOn => "Clic sur un segment, un cercle ou une courbe : y placer un point",
            },
        }
    }

    pub fn kind(self, construction: &Construction) -> &'static str {
        match self {
            Language::English => match construction {
                Construction::Point {
                    position: Expr::Constant(_),
                } => "free point",
                Construction::Point { .. } => "point",
                Construction::PointOn { .. } => "point on object",
                Construction::Number { .. } => "parameter",
                Construction::Segment { .. } => "segment",
                Construction::Circle { .. } => "circle",
                Construction::Graph { .. } => "graph",
                Construction::Curve { .. } => "parametric curve",
                Construction::Camera { .. } => "camera",
            },
            Language::French => match construction {
                Construction::Point {
                    position: Expr::Constant(_),
                } => "point libre",
                Construction::Point { .. } => "point",
                Construction::PointOn { .. } => "point sur un objet",
                Construction::Number { .. } => "paramètre",
                Construction::Segment { .. } => "segment",
                Construction::Circle { .. } => "cercle",
                Construction::Graph { .. } => "graphe",
                Construction::Curve { .. } => "courbe paramétrée",
                Construction::Camera { .. } => "caméra",
            },
        }
    }

    pub fn list(self, names: &[String]) -> String {
        const SHOWN: usize = 5;
        let and = match self {
            Language::English => "and",
            Language::French => "et",
        };
        if names.len() > SHOWN {
            let others = self.others(names.len() - SHOWN);
            return format!("{} {and} {others}", names[..SHOWN].join(", "));
        }
        match names.split_last() {
            None => String::new(),
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} {and} {last}", rest.join(", ")),
        }
    }

    fn others(self, count: usize) -> String {
        match (self, count) {
            (Language::English, 1) => "1 other".to_string(),
            (Language::English, count) => format!("{count} others"),
            (Language::French, 1) => "1 autre".to_string(),
            (Language::French, count) => format!("{count} autres"),
        }
    }

    pub fn section(self, section: Section) -> &'static str {
        match self {
            Language::English => match section {
                Section::Parameters => "Parameters",
                Section::Cameras => "Camera",
                Section::Figures => "Figures",
            },
            Language::French => match section {
                Section::Parameters => "Paramètres",
                Section::Cameras => "Caméra",
                Section::Figures => "Figures",
            },
        }
    }

    pub fn select_all(self) -> &'static str {
        match self {
            Language::English => "Select All",
            Language::French => "Tout sélectionner",
        }
    }

    pub fn depends_on(self, names: &[String]) -> String {
        match self {
            Language::English => format!("Depends on {}", self.list(names)),
            Language::French => format!("Dépend de {}", self.list(names)),
        }
    }

    pub fn depends_on_selection(self) -> &'static str {
        match self {
            Language::English => "Depends on the selection",
            Language::French => "Dépend de la sélection",
        }
    }

    pub fn no_objects(self) -> &'static str {
        match self {
            Language::English => "No objects yet",
            Language::French => "Aucun objet pour l'instant",
        }
    }

    pub fn objects_selected(self, count: usize) -> String {
        match self {
            Language::English => format!("{count} objects selected"),
            Language::French => format!("{count} objets sélectionnés"),
        }
    }

    pub fn applies_to_all(self) -> &'static str {
        match self {
            Language::English => "The settings below apply to all of them at once.",
            Language::French => "Les réglages ci-dessous s'appliquent à tous en même temps.",
        }
    }

    pub fn style(self) -> &'static str {
        match self {
            Language::English | Language::French => "Style",
        }
    }

    pub fn properties(self) -> &'static str {
        match self {
            Language::English => "Properties",
            Language::French => "Propriétés",
        }
    }

    pub fn field(self, field: Field, variable: &str) -> String {
        let fixed = match self {
            Language::English => match field {
                Field::Value => "Value",
                Field::Position => "Position",
                Field::Start => "Start",
                Field::End => "End",
                Field::Center => "Center",
                Field::Radius => "Radius",
                Field::Parameter => "Parameter",
                Field::Extent => "Extent",
                Field::Function => return format!("f({variable})"),
                Field::From => return format!("From {variable} ="),
                Field::To => return format!("To {variable} ="),
            },
            Language::French => match field {
                Field::Value => "Valeur",
                Field::Position => "Position",
                Field::Start => "Début",
                Field::End => "Fin",
                Field::Center => "Centre",
                Field::Radius => "Rayon",
                Field::Parameter => "Paramètre",
                Field::Extent => "Étendue",
                Field::Function => return format!("f({variable})"),
                Field::From => return format!("De {variable} ="),
                Field::To => return format!("À {variable} ="),
            },
        };
        fixed.to_string()
    }

    pub fn common_style(self) -> &'static str {
        match self {
            Language::English => "Common style",
            Language::French => "Style commun",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Language::English => "Color",
            Language::French => "Couleur",
        }
    }

    pub fn swatch(self, swatch: Swatch) -> &'static str {
        match self {
            Language::English => match swatch {
                Swatch::Blue => "Blue",
                Swatch::Orange => "Orange",
                Swatch::Green => "Green",
                Swatch::Purple => "Purple",
                Swatch::Red => "Red",
                Swatch::Yellow => "Yellow",
                Swatch::Black => "Black",
                Swatch::Gray => "Gray",
            },
            Language::French => match swatch {
                Swatch::Blue => "Bleu",
                Swatch::Orange => "Orange",
                Swatch::Green => "Vert",
                Swatch::Purple => "Violet",
                Swatch::Red => "Rouge",
                Swatch::Yellow => "Jaune",
                Swatch::Black => "Noir",
                Swatch::Gray => "Gris",
            },
        }
    }

    pub fn automatic(self) -> &'static str {
        match self {
            Language::English => "Automatic",
            Language::French => "Automatique",
        }
    }

    pub fn automatic_help(self) -> &'static str {
        match self {
            Language::English => "Follows the foreground color of the canvas",
            Language::French => "Suit la couleur d'avant-plan du canevas",
        }
    }

    pub fn other_color(self) -> &'static str {
        match self {
            Language::English => "Other",
            Language::French => "Autre",
        }
    }

    pub fn mixed(self) -> &'static str {
        match self {
            Language::English => "mixed",
            Language::French => "mixte",
        }
    }

    pub fn line_width(self) -> &'static str {
        match self {
            Language::English => "Line width",
            Language::French => "Épaisseur des traits",
        }
    }

    pub fn point_size(self) -> &'static str {
        match self {
            Language::English => "Point size",
            Language::French => "Taille des points",
        }
    }

    pub fn stroke(self) -> &'static str {
        match self {
            Language::English => "Stroke",
            Language::French => "Trait",
        }
    }

    pub fn line_style(self, line: LineStyle) -> &'static str {
        match self {
            Language::English => match line {
                LineStyle::Solid => "Solid",
                LineStyle::Dashed => "Dashed",
                LineStyle::Dotted => "Dotted",
            },
            Language::French => match line {
                LineStyle::Solid => "Plein",
                LineStyle::Dashed => "Tirets",
                LineStyle::Dotted => "Points",
            },
        }
    }

    pub fn order(self) -> &'static str {
        match self {
            Language::English => "Order",
            Language::French => "Ordre",
        }
    }

    pub fn reorder(self, action: Reorder) -> &'static str {
        match self {
            Language::English => match action {
                Reorder::Front => "Bring to Front",
                Reorder::Forward => "Bring Forward",
                Reorder::Backward => "Send Backward",
                Reorder::Back => "Send to Back",
            },
            Language::French => match action {
                Reorder::Front => "Premier plan",
                Reorder::Forward => "Avancer",
                Reorder::Backward => "Reculer",
                Reorder::Back => "Arrière-plan",
            },
        }
    }

    pub fn delete(self) -> &'static str {
        match self {
            Language::English => "Delete",
            Language::French => "Supprimer",
        }
    }

    pub fn also_delete_dependents(self) -> &'static str {
        match self {
            Language::English => "Also delete the dependent objects?",
            Language::French => "Supprimer aussi les objets dépendants ?",
        }
    }

    pub fn also_deletes(self, selected: &[String], dependents: &[String]) -> String {
        let (selected, dependents) = (self.list(selected), self.list(dependents));
        match self {
            Language::English => format!("Deleting {selected} also deletes {dependents}."),
            Language::French => format!("Supprimer {selected} supprime aussi {dependents}."),
        }
    }

    pub fn cannot_restyle(self) -> &'static str {
        match self {
            Language::English => "The style could not be changed.",
            Language::French => "Impossible de changer le style.",
        }
    }

    pub fn rename(self) -> &'static str {
        match self {
            Language::English => "Rename",
            Language::French => "Renommer",
        }
    }

    pub fn cannot_rename(self) -> &'static str {
        match self {
            Language::English => "The object could not be renamed.",
            Language::French => "Impossible de renommer l'objet.",
        }
    }

    pub fn name_error(self, error: NameError) -> &'static str {
        match self {
            Language::English => match error {
                NameError::Malformed => {
                    "A name starts with a letter, without spaces: A, A_1, A', alpha, [AB]."
                }
                NameError::Reserved => "This word is reserved for formulas.",
                NameError::Taken => "Another object already has this name.",
            },
            Language::French => match error {
                NameError::Malformed => {
                    "Un nom commence par une lettre, sans espace : A, A_1, A', alpha, [AB]."
                }
                NameError::Reserved => "Ce mot est réservé aux formules.",
                NameError::Taken => "Un autre objet porte déjà ce nom.",
            },
        }
    }

    pub fn cannot_reorder(self) -> &'static str {
        match self {
            Language::English => "The drawing order could not be changed.",
            Language::French => "Impossible de changer l'ordre de dessin.",
        }
    }

    pub fn cannot_move(self) -> &'static str {
        match self {
            Language::English => "The object could not be moved.",
            Language::French => "Impossible de déplacer l'objet.",
        }
    }

    pub fn cannot_delete(self) -> &'static str {
        match self {
            Language::English => "The selection could not be deleted.",
            Language::French => "Impossible de supprimer la sélection.",
        }
    }

    pub fn cannot_create(self) -> &'static str {
        match self {
            Language::English => "The object could not be created.",
            Language::French => "Impossible de créer l'objet.",
        }
    }

    pub fn command_failure(self, error: &CommandError) -> &'static str {
        match self {
            Language::English => match error {
                CommandError::IdsExhausted => "This scene has no number left for a new object.",
                CommandError::IdNotReserved(_)
                | CommandError::IdTaken(_)
                | CommandError::UnknownObject(_)
                | CommandError::StepOutOfRange(_)
                | CommandError::IndexOutOfRange(_)
                | CommandError::Cycle(_)
                | CommandError::OrphanReference(_)
                | CommandError::TooDeep(_)
                | CommandError::InvalidName(_)
                | CommandError::NameTaken(_) => "An unexpected error occurred.",
            },
            Language::French => match error {
                CommandError::IdsExhausted => {
                    "Cette scène n'a plus de numéro disponible pour un nouvel objet."
                }
                CommandError::IdNotReserved(_)
                | CommandError::IdTaken(_)
                | CommandError::UnknownObject(_)
                | CommandError::StepOutOfRange(_)
                | CommandError::IndexOutOfRange(_)
                | CommandError::Cycle(_)
                | CommandError::OrphanReference(_)
                | CommandError::TooDeep(_)
                | CommandError::InvalidName(_)
                | CommandError::NameTaken(_) => "Une erreur inattendue s'est produite.",
            },
        }
    }

    pub fn step(self, number: usize) -> String {
        match self {
            Language::English => format!("Step {number}"),
            Language::French => format!("Étape {number}"),
        }
    }

    pub fn step_of(self, number: usize, count: usize) -> String {
        match self {
            Language::English => format!("Step {number} of {count}"),
            Language::French => format!("Étape {number} sur {count}"),
        }
    }

    pub fn pause(self) -> &'static str {
        match self {
            Language::English => "pause",
            Language::French => "pause",
        }
    }

    pub fn after(self, seconds: f64) -> String {
        let seconds = self.number(seconds);
        match self {
            Language::English => format!("after {seconds} s"),
            Language::French => format!("après {seconds} s"),
        }
    }

    pub fn property(self, property: Property) -> Option<&'static str> {
        match self {
            Language::English => match property {
                Property::Value => None,
                Property::Position => Some("position"),
                Property::Start => Some("start"),
                Property::End => Some("end"),
                Property::Center => Some("center"),
                Property::Radius => Some("radius"),
                Property::Extent => Some("extent"),
                Property::Parameter => Some("parameter"),
            },
            Language::French => match property {
                Property::Value => None,
                Property::Position => Some("position"),
                Property::Start => Some("début"),
                Property::End => Some("fin"),
                Property::Center => Some("centre"),
                Property::Radius => Some("rayon"),
                Property::Extent => Some("étendue"),
                Property::Parameter => Some("paramètre"),
            },
        }
    }

    pub fn easing(self, easing: Easing) -> String {
        let label = match self {
            Language::English => match easing {
                Easing::Linear => "Linear",
                Easing::Smooth => "Smooth",
                Easing::InSine => "Sine: in",
                Easing::OutSine => "Sine: out",
                Easing::InOutSine => "Sine: in and out",
                Easing::InQuad => "Quadratic: in",
                Easing::OutQuad => "Quadratic: out",
                Easing::InOutQuad => "Quadratic: in and out",
                Easing::InCubic => "Cubic: in",
                Easing::OutCubic => "Cubic: out",
                Easing::InOutCubic => "Cubic: in and out",
                Easing::InExpo => "Exponential: in",
                Easing::OutExpo => "Exponential: out",
                Easing::InOutExpo => "Exponential: in and out",
                Easing::InBack => "Back: in",
                Easing::OutBack => "Back: out",
                Easing::InOutBack => "Back: in and out",
                Easing::InElastic => "Elastic: in",
                Easing::OutElastic => "Elastic: out",
                Easing::InOutElastic => "Elastic: in and out",
                Easing::InBounce => "Bounce: in",
                Easing::OutBounce => "Bounce: out",
                Easing::InOutBounce => "Bounce: in and out",
                Easing::ThereAndBack => "There and back",
                Easing::ThereAndBackPause { pause_ratio } => {
                    let percent = self.number(pause_ratio * 100.0);
                    return format!("There and back with pause ({percent}%)");
                }
                Easing::RushInto => "Rush into",
                Easing::RushFrom => "Rush from",
                Easing::DoubleSmooth => "Double smooth",
                Easing::Wiggle { wiggles } => {
                    let count = self.number(wiggles);
                    let unit = if count == "1" { "time" } else { "times" };
                    return format!("Wiggle ({count} {unit})");
                }
                Easing::Lingering => "Lingering",
            },
            Language::French => match easing {
                Easing::Linear => "Linéaire",
                Easing::Smooth => "Doux",
                Easing::InSine => "Sinus : entrée",
                Easing::OutSine => "Sinus : sortie",
                Easing::InOutSine => "Sinus : entrée et sortie",
                Easing::InQuad => "Quadratique : entrée",
                Easing::OutQuad => "Quadratique : sortie",
                Easing::InOutQuad => "Quadratique : entrée et sortie",
                Easing::InCubic => "Cubique : entrée",
                Easing::OutCubic => "Cubique : sortie",
                Easing::InOutCubic => "Cubique : entrée et sortie",
                Easing::InExpo => "Exponentielle : entrée",
                Easing::OutExpo => "Exponentielle : sortie",
                Easing::InOutExpo => "Exponentielle : entrée et sortie",
                Easing::InBack => "Recul : entrée",
                Easing::OutBack => "Recul : sortie",
                Easing::InOutBack => "Recul : entrée et sortie",
                Easing::InElastic => "Élastique : entrée",
                Easing::OutElastic => "Élastique : sortie",
                Easing::InOutElastic => "Élastique : entrée et sortie",
                Easing::InBounce => "Rebond : entrée",
                Easing::OutBounce => "Rebond : sortie",
                Easing::InOutBounce => "Rebond : entrée et sortie",
                Easing::ThereAndBack => "Aller-retour",
                Easing::ThereAndBackPause { pause_ratio } => {
                    let percent = self.number(pause_ratio * 100.0);
                    return format!("Aller-retour avec pause ({percent} %)");
                }
                Easing::RushInto => "Élan vers",
                Easing::RushFrom => "Élan depuis",
                Easing::DoubleSmooth => "Double doux",
                Easing::Wiggle { wiggles } => {
                    let count = self.number(wiggles);
                    return format!("Tremblement ({count} fois)");
                }
                Easing::Lingering => "Lent à partir",
            },
        };
        label.to_string()
    }

    pub fn number(self, value: f64) -> String {
        let text = format!("{value:.2}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        let text = if text == "-0" { "0" } else { text };
        self.decimal_separator(text)
    }

    pub fn fixed(self, value: f64, decimals: usize) -> String {
        self.decimal_separator(&format!("{value:.decimals$}"))
    }

    pub fn value(self, value: &Value) -> String {
        let separator = match self {
            Language::English => ", ",
            Language::French => " ; ",
        };
        match value {
            Value::Real(real) => self.number(*real),
            Value::Complex(z) if z.im < 0.0 => {
                format!("{} − {} i", self.number(z.re), self.number(-z.im))
            }
            Value::Complex(z) => format!("{} + {} i", self.number(z.re), self.number(z.im)),
            Value::Vector(v) if v.z != 0.0 => format!(
                "({}{separator}{}{separator}{})",
                self.number(v.x),
                self.number(v.y),
                self.number(v.z)
            ),
            Value::Vector(v) => format!("({}{separator}{})", self.number(v.x), self.number(v.y)),
        }
    }

    fn decimal_separator(self, text: &str) -> String {
        match self {
            Language::English => text.to_string(),
            Language::French => text.replace('.', ","),
        }
    }
}

#[cfg(test)]
mod tests;
