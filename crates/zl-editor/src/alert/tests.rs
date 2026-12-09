use super::*;
use rfd::MessageDialogResult;

#[test]
fn only_the_delete_button_or_ok_confirms_a_deletion() {
    for language in Language::ALL {
        let delete = MessageDialogResult::Custom(language.delete().to_string());
        let cancel = MessageDialogResult::Custom(language.cancel().to_string());
        assert!(confirmed(delete, language), "{language:?}");
        assert!(!confirmed(cancel, language), "{language:?}");
    }
    let language = Language::French;
    assert!(confirmed(MessageDialogResult::Ok, language));
    for refusal in [
        MessageDialogResult::Cancel,
        MessageDialogResult::Yes,
        MessageDialogResult::No,
    ] {
        assert!(!confirmed(refusal.clone(), language), "{refusal:?}");
    }
}
