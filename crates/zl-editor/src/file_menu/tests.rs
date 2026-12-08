use super::*;
use rfd::MessageDialogResult;

#[test]
fn the_buttons_of_the_alert_are_read_by_their_label() {
    for language in Language::ALL {
        let save = MessageDialogResult::Custom(language.save().to_string());
        let discard = MessageDialogResult::Custom(language.dont_save().to_string());
        let cancel = MessageDialogResult::Custom(language.cancel().to_string());
        assert_eq!(choice(save, language), Choice::Save, "{language:?}");
        assert_eq!(choice(discard, language), Choice::Discard, "{language:?}");
        assert_eq!(choice(cancel, language), Choice::Cancel, "{language:?}");
    }
}

#[test]
fn standard_buttons_mean_save_discard_and_cancel() {
    let language = Language::French;
    assert_eq!(choice(MessageDialogResult::Yes, language), Choice::Save);
    assert_eq!(choice(MessageDialogResult::No, language), Choice::Discard);
    assert_eq!(
        choice(MessageDialogResult::Cancel, language),
        Choice::Cancel
    );
}

#[test]
fn a_path_is_named_by_its_file_name() {
    assert_eq!(display_name(Path::new("/cours/cercle.zl")), "cercle.zl");
    assert_eq!(display_name(Path::new("/")), "/");
}

#[test]
fn file_errors_are_sorted_into_problems() {
    use std::io::ErrorKind;
    assert_eq!(FileProblem::of(ErrorKind::NotFound), FileProblem::Missing);
    assert_eq!(
        FileProblem::of(ErrorKind::PermissionDenied),
        FileProblem::Denied
    );
    assert_eq!(
        FileProblem::of(ErrorKind::ReadOnlyFilesystem),
        FileProblem::Denied
    );
    assert_eq!(
        FileProblem::of(ErrorKind::InvalidData),
        FileProblem::Invalid
    );
    assert_eq!(FileProblem::of(ErrorKind::Unsupported), FileProblem::Newer);
    assert_eq!(
        FileProblem::of(ErrorKind::StorageFull),
        FileProblem::DiskFull
    );
    assert_eq!(
        FileProblem::of(ErrorKind::Interrupted),
        FileProblem::Unexpected
    );
}

#[test]
fn an_ok_answer_or_an_unknown_label_cancels() {
    let language = Language::French;
    assert_eq!(choice(MessageDialogResult::Ok, language), Choice::Cancel);
    assert_eq!(
        choice(MessageDialogResult::Custom("Autre".to_string()), language),
        Choice::Cancel
    );
}
