use crate::language::Language;
use zl_scene::CommandError;

pub fn command_failure(title: &str, error: &CommandError, language: Language) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(title)
        .set_description(format!("{}\n\n{error:?}", language.command_failure(error)))
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

pub fn confirm_deletion(selected: &[String], dependents: &[String], language: Language) -> bool {
    let buttons = rfd::MessageButtons::OkCancelCustom(
        language.delete().to_string(),
        language.cancel().to_string(),
    );
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(language.also_delete_dependents())
        .set_description(language.also_deletes(selected, dependents))
        .set_buttons(buttons)
        .show();
    confirmed(answer, language)
}

fn confirmed(answer: rfd::MessageDialogResult, language: Language) -> bool {
    match answer {
        rfd::MessageDialogResult::Custom(label) => label == language.delete(),
        rfd::MessageDialogResult::Ok => true,
        rfd::MessageDialogResult::Yes
        | rfd::MessageDialogResult::No
        | rfd::MessageDialogResult::Cancel => false,
    }
}

#[cfg(test)]
mod tests;
