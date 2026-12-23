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
        ["Title", "Caption", "Body", "Only a caption", "Only a body"]
    );
}

#[test]
fn card_actions() {
    let s = card_actions::screen();
    assert!(label(&s, "Right").x > 800.0, "at the end by default");
    assert!(label(&s, "Left").x < 100.0);
    assert!(label(&s, "Right").y >= 12.0, "clear of a separator above");
}
