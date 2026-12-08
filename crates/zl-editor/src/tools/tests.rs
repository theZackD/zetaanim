use super::*;

fn pressed(key: egui::Key, modifiers: egui::Modifiers) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        ..Default::default()
    }
}

fn run(ctx: &egui::Context, input: egui::RawInput, ui: impl FnMut(&mut egui::Ui)) {
    let mut output = ctx.run_ui(input, ui);
    output.textures_delta.clear();
}

fn chosen(ctx: &egui::Context, input: egui::RawInput) -> Option<Request> {
    let mut chosen = None;
    run(ctx, input, |ui| {
        if let Some(request) = shortcut(ui.ctx()) {
            chosen = Some(request);
        }
    });
    chosen
}

#[test]
fn each_tool_has_its_own_letter() {
    let ctx = egui::Context::default();
    for tool in Tool::ALL {
        let key = tool.shortcut().logical_key;
        assert_eq!(
            chosen(&ctx, pressed(key, egui::Modifiers::NONE)),
            Some(Request::Choose(tool)),
            "{tool:?}"
        );
    }
}

#[test]
fn escape_is_a_request_of_its_own() {
    let ctx = egui::Context::default();
    assert_eq!(
        chosen(&ctx, pressed(egui::Key::Escape, egui::Modifiers::NONE)),
        Some(Request::Escape)
    );
}

#[test]
fn letters_with_command_are_left_to_other_shortcuts() {
    let ctx = egui::Context::default();
    for tool in Tool::ALL {
        let key = tool.shortcut().logical_key;
        assert_eq!(
            chosen(&ctx, pressed(key, egui::Modifiers::COMMAND)),
            None,
            "{tool:?}"
        );
    }
}

#[test]
fn letters_typed_in_a_text_field_do_not_change_the_tool() {
    let ctx = egui::Context::default();
    let mut text = String::new();
    run(&ctx, egui::RawInput::default(), |ui| {
        ui.text_edit_singleline(&mut text).request_focus();
    });
    let mut chosen = None;
    run(&ctx, pressed(egui::Key::S, egui::Modifiers::NONE), |ui| {
        if let Some(request) = shortcut(ui.ctx()) {
            chosen = Some(request);
        }
        ui.text_edit_singleline(&mut text);
    });
    assert_eq!(chosen, None);
}

#[test]
fn escape_is_left_to_an_open_menu() {
    let ctx = egui::Context::default();
    let mut chosen = None;
    run(
        &ctx,
        pressed(egui::Key::Escape, egui::Modifiers::NONE),
        |ui| {
            egui::Popup::open_id(ui.ctx(), egui::Id::unique("menu"));
            if let Some(request) = shortcut(ui.ctx()) {
                chosen = Some(request);
            }
        },
    );
    assert_eq!(chosen, None);
}
