use super::*;

page!(card, "card");
page!(card_section, "card-section");
page!(card_actions, "card-actions");

#[test]
fn card() {
    let s = card::screen();
    let (raised, plain) = (around(&s, "Raised"), around(&s, "Plain"));
    assert_eq!(raised.bg_color_start, card::colors::SURFACE);
    assert!(
        raised.style[1] > 0.0 && raised.extra[0] == 1.0,
        "a shadow and a border"
    );
    assert!(
        plain.style[1] == 0.0 && plain.extra[0] == 0.0,
        "flat, not bordered"
    );
}

#[test]
fn card_section() {
    let s = card_section::screen();
    assert_eq!(
        s.texts(),
        [
            "Title",
            "Caption",
            "Body",
            "Only a caption",
            "Only a body",
            "One side",
            "Other side"
        ]
    );
}

#[test]
fn card_actions() {
    let s = card_actions::screen();
    assert!(label(&s, "Right").x > 800.0, "at the end by default");
    assert!(label(&s, "Left").x < 100.0);
    assert!(label(&s, "Right").y >= 12.0, "clear of a separator above");
}

#[test]
fn card_square() {
    let s = card::screen();
    assert_eq!(around(&s, "Sharp").style[0], 0.0);
    assert!(around(&s, "Raised").style[0] > 0.0);
}

#[test]
fn a_horizontal_section_folds_on_a_phone() {
    let mut s = card_section::screen();
    let at = |s: &Screen<card_section::UiState>, text| (label(s, text).x, label(s, text).y);
    let (one, other) = (at(&s, "One side"), at(&s, "Other side"));
    assert!(other.0 > one.0 + 100.0 && other.1 == one.1, "side by side");
    s.resize(320.0, 800.0);
    let (one, other) = (at(&s, "One side"), at(&s, "Other side"));
    assert!(other.0 == one.0 && other.1 > one.1, "below each other");
}

#[test]
fn card_actions_align() {
    let s = card_actions::screen();
    let wide = s.drawn()[0].rect[2].max(900.0);
    let x = |text| label(&s, text).x;
    assert!((wide * 0.4..wide * 0.6).contains(&x("Middle")));
    assert!(x("First") < 30.0 && x("Last") > wide * 0.7, "between");
    assert!((wide * 0.3..wide * 0.6).contains(&x("Around")));
    assert!((wide * 0.3..wide * 0.6).contains(&x("Evenly")));
    assert!(x("Top") > 800.0 && x("Top") == x("Under"), "vertical");
    assert!(label(&s, "Under").y > label(&s, "Top").y + 10.0);
    assert!(x("Under left") < 30.0);
}
