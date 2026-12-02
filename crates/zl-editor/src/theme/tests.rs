use super::*;

#[test]
fn classic_logo_is_a_readable_png() {
    let logo = eframe::icon_data::from_png_bytes(Theme::classic().logo()).expect("logo decodes");
    assert!(logo.width > 0 && logo.height > 0);
    assert_eq!(logo.rgba.len(), (logo.width * logo.height * 4) as usize);
}

#[test]
fn application_icon_is_a_square_png() {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png"))
        .expect("icon decodes");
    assert_eq!(icon.width, icon.height);
}

#[test]
fn bundled_fonts_are_truetype_files() {
    let theme = Theme::classic();
    for font in [theme.text_font, theme.strong_font, theme.mono_font] {
        assert_eq!(&font[..4], &[0, 1, 0, 0]);
    }
}

#[test]
fn theme_fonts_come_first_and_keep_egui_fallbacks() {
    let fonts = Theme::classic().font_definitions();
    let first = |family: &FontFamily| fonts.families[family][0].clone();
    assert_eq!(first(&FontFamily::Proportional), TEXT_FONT);
    assert_eq!(first(&FontFamily::Monospace), MONO_FONT);
    assert_eq!(first(&strong_family()), STRONG_FONT);
    let defaults = FontDefinitions::default();
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        for fallback in &defaults.families[&family] {
            assert!(fonts.families[&family].contains(fallback), "{fallback}");
        }
    }
    for fallback in &defaults.families[&FontFamily::Proportional] {
        assert!(
            fonts.families[&strong_family()].contains(fallback),
            "{fallback}"
        );
    }
}
