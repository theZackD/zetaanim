use crate::document::Document;
use crate::language::Language;
use eframe::egui;
use std::io;
use std::path::{Path, PathBuf};
use zl_scene::Scene;

pub const NEW: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::N);
pub const OPEN: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::O);
pub const SAVE: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::S);
pub const SAVE_AS: egui::KeyboardShortcut = egui::KeyboardShortcut::new(
    egui::Modifiers::COMMAND.plus(egui::Modifiers::SHIFT),
    egui::Key::S,
);

const EXTENSION: &str = "zl";

#[derive(Clone, Copy)]
pub enum FileAction {
    New,
    Open,
    Save,
    SaveAs,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileProblem {
    Missing,
    Denied,
    Invalid,
    Newer,
    DiskFull,
    Unexpected,
}

impl FileProblem {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "io::ErrorKind is non-exhaustive: Rust requires an arm for the kinds added later"
    )]
    pub fn of(kind: io::ErrorKind) -> FileProblem {
        match kind {
            io::ErrorKind::NotFound => FileProblem::Missing,
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
                FileProblem::Denied
            }
            io::ErrorKind::InvalidData => FileProblem::Invalid,
            io::ErrorKind::Unsupported => FileProblem::Newer,
            io::ErrorKind::StorageFull => FileProblem::DiskFull,
            _ => FileProblem::Unexpected,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Choice {
    Save,
    Discard,
    Cancel,
}

pub fn shortcut(ctx: &egui::Context) -> Option<FileAction> {
    ctx.input_mut(|i| {
        if i.consume_shortcut(&SAVE_AS) {
            Some(FileAction::SaveAs)
        } else if i.consume_shortcut(&SAVE) {
            Some(FileAction::Save)
        } else if i.consume_shortcut(&OPEN) {
            Some(FileAction::Open)
        } else if i.consume_shortcut(&NEW) {
            Some(FileAction::New)
        } else {
            None
        }
    })
}

pub fn menu(ui: &mut egui::Ui, language: Language) -> Option<FileAction> {
    let mut chosen = None;
    ui.menu_button(language.file(), |ui| {
        let entries = [
            (FileAction::New, language.new_document(), NEW),
            (FileAction::Open, language.open(), OPEN),
            (FileAction::Save, language.save(), SAVE),
            (FileAction::SaveAs, language.save_as(), SAVE_AS),
        ];
        for (action, label, shortcut) in entries {
            let keys = ui.ctx().format_shortcut(&shortcut);
            if ui
                .add(egui::Button::new(label).shortcut_text(keys))
                .clicked()
            {
                chosen = Some(action);
                ui.close();
            }
        }
    });
    chosen
}

pub fn run(action: FileAction, document: &mut Document, language: Language) {
    match action {
        FileAction::New => {
            if may_discard(document, language) {
                *document = Document::new(Scene::new(), None);
            }
        }
        FileAction::Open => {
            if may_discard(document, language) {
                open(document, language);
            }
        }
        FileAction::Save => {
            save_current(document, language);
        }
        FileAction::SaveAs => {
            save_as(document, language);
        }
    }
}

pub fn may_discard(document: &mut Document, language: Language) -> bool {
    if !document.history.is_modified() {
        return true;
    }
    let name = match document.file_name() {
        Some(name) => name,
        None => language.untitled().to_string(),
    };
    let buttons = rfd::MessageButtons::YesNoCancelCustom(
        language.save().to_string(),
        language.dont_save().to_string(),
        language.cancel().to_string(),
    );
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(language.save_changes(&name))
        .set_description(language.changes_will_be_lost())
        .set_buttons(buttons)
        .show();
    match choice(answer, language) {
        Choice::Save => save_current(document, language),
        Choice::Discard => true,
        Choice::Cancel => false,
    }
}

pub fn report_open_failure(path: &Path, error: &io::Error, language: Language) {
    let title = language.cannot_open(&display_name(path));
    report(
        title,
        language.open_failure(FileProblem::of(error.kind())),
        error,
    );
}

fn choice(answer: rfd::MessageDialogResult, language: Language) -> Choice {
    match answer {
        rfd::MessageDialogResult::Custom(label) if label == language.save() => Choice::Save,
        rfd::MessageDialogResult::Custom(label) if label == language.dont_save() => Choice::Discard,
        rfd::MessageDialogResult::Yes => Choice::Save,
        rfd::MessageDialogResult::No => Choice::Discard,
        rfd::MessageDialogResult::Ok
        | rfd::MessageDialogResult::Cancel
        | rfd::MessageDialogResult::Custom(_) => Choice::Cancel,
    }
}

fn dialog(language: Language) -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter(language.scene_files(), &[EXTENSION])
}

fn open(document: &mut Document, language: Language) {
    let Some(path) = dialog(language).pick_file() else {
        return;
    };
    match Scene::load(&path) {
        Ok(scene) => *document = Document::new(scene, Some(path)),
        Err(error) => report_open_failure(&path, &error, language),
    }
}

fn save_current(document: &mut Document, language: Language) -> bool {
    match document.path.clone() {
        Some(path) => save(document, path, language),
        None => save_as(document, language),
    }
}

fn save_as(document: &mut Document, language: Language) -> bool {
    let name = match document.file_name() {
        Some(name) => name,
        None => format!("{}.{EXTENSION}", language.untitled()),
    };
    let Some(mut path) = dialog(language).set_file_name(name).save_file() else {
        return false;
    };
    if path.extension().is_none() {
        path.set_extension(EXTENSION);
    }
    save(document, path, language)
}

fn save(document: &mut Document, path: PathBuf, language: Language) -> bool {
    let title = language.cannot_save(&display_name(&path));
    match document.save_to(path) {
        Ok(()) => true,
        Err(error) => {
            report(
                title,
                language.save_failure(FileProblem::of(error.kind())),
                &error,
            );
            false
        }
    }
}

fn report(title: String, reason: &str, error: &io::Error) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(title)
        .set_description(format!("{reason}\n\n{error}"))
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

fn display_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests;
