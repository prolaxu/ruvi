use super::*;
use ruvi::NamedKey;

page!(color_picker, "color-picker");
page!(file, "file");
page!(uploader, "uploader");
page!(form, "form");
page!(input, "input");
page!(textarea, "textarea");
page!(field, "field");
page!(field_frame, "field-frame");
page!(checkbox, "checkbox");
page!(toggle, "toggle");
page!(radio, "radio");
page!(option_group, "option-group");
page!(number_input, "number-input");
page!(search, "search");
page!(rating, "rating");
page!(date, "date");
page!(time, "time");

fn select_all<V: View>(s: &mut Screen<V>) {
    s.press_with(
        ruvi::ModifiersState::CONTROL,
        ruvi::Key::Character("a".into()),
    );
}

#[test]
fn a_form_is_sent_when_all_of_it_is_right() {
    let mut s = form::screen();
    assert_eq!(s.ui().focused_input(), Some("page.name"), "autofocus");
    assert!(!s.shows("This is needed"), "nothing is wrong yet");
    s.click("Sign up");
    assert_eq!((s.ui().page.sent, s.ui().page.right), (0, 0));
    assert!(
        s.shows("This is needed") && !s.shows("You have to agree"),
        "only the first"
    );
    assert_eq!(s.ui().page.wrong, "This is needed");
    assert_eq!(s.ui().focused_input(), Some("page.name"));
    // The next that is wrong gets the focus, a checkbox too.
    s.type_text("Grace");
    assert!(!s.shows("This is needed"), "it is right now");
    s.press(NamedKey::Enter);
    assert!(s.shows("You have to agree") && s.ui().page.sent == 0);
    s.press(NamedKey::Space);
    assert!(s.ui().page.agree && !s.shows("You have to agree"));
    s.click("Sign up");
    assert_eq!((s.ui().page.sent, s.ui().page.right), (1, 1));
    assert_eq!(s.ui().page.name, "");
    assert!(!s.shows("This is needed"), "it starts anew once it is sent");
    s.click("Nothing");
    assert_eq!(s.ui().page.sent, 1);
}

#[test]
fn rules_are_looked_at_while_typing_or_after() {
    let mut s = form::screen();
    s.type_text("ad");
    assert!(s.shows("At least 3 characters"));
    s.type_text("a");
    assert!(s.shows("ada is taken"), "a method of the store");
    // `lazy-rules`: once it was left.
    s.click("Email");
    s.type_text("ada@");
    assert!(!s.shows("Not an email address"));
    s.click("Nothing");
    assert!(s.shows("Not an email address"));
    s.click("Email");
    s.press(NamedKey::End);
    s.type_text("example.com");
    assert!(!s.shows("Not an email address"), "{:?}", s.texts());
    s.press(NamedKey::Backspace);
    s.press(NamedKey::Backspace);
    assert!(s.shows("Not an email address"), "and from then on at once");
    // Leaving one that was never typed in tells too.
    let mut s = form::screen();
    s.click("Email");
    assert!(s.shows("This is needed"));
}

#[test]
fn a_form_is_reset() {
    let mut s = form::screen();
    s.type_text("ab");
    s.click("I agree");
    s.click("Sign up");
    assert!(s.shows("At least 3 characters"));
    s.click("Start again");
    let page = &s.ui().page;
    assert_eq!(
        (page.emptied, page.name.as_str(), page.agree),
        (1, "", false)
    );
    assert!(!s.shows("At least 3 characters") && !s.shows("This is needed"));
    assert_eq!(s.ui().focused_input(), Some("page.name"), "autofocus again");
    s.click("Empty");
    assert_eq!(s.ui().page.emptied, 11);
    assert_eq!(s.ui().focused_input(), None, "no-reset-focus");
}

#[test]
fn a_store_asks_a_form() {
    let mut s = form::screen();
    s.click("Look");
    assert!(s.shows("This is needed"));
    s.click("Forget");
    assert!(!s.shows("This is needed"));
    s.ui_mut().page.name = "Grace".into();
    s.ui_mut().page.agree = true;
    s.update();
    s.click("Look");
    assert_eq!((s.ui().page.right, s.ui().page.sent), (1, 0));
    s.click("Ask");
    assert_eq!((s.ui().page.right, s.ui().page.sent), (2, 1));
    s.click("Restart");
    assert_eq!(s.ui().page.emptied, 1);
}

#[test]
fn a_greedy_form_shows_all_that_is_wrong() {
    let mut s = form::screen();
    s.click("Code");
    s.type_text("12");
    assert!(s.shows("Not written as it should be"));
    s.type_text("-AB");
    assert!(!s.shows("Not written as it should be"));
    select_all(&mut s);
    s.type_text("00-AB");
    assert!(s.shows("Not one of ours"), "a function of the app");
    s.click("Order");
    assert!(
        s.shows("This is needed") && s.shows("Pick a size"),
        "{:?}",
        s.texts()
    );
    assert!(!s.shows("Too short") && s.ui().page.sent == 0);
    assert_eq!(s.ui().page.right, 10, "@click runs all the same");
    // no-error-focus: the keyboard isn't taken.
    assert_eq!(s.ui().focused_input(), None);
    s.click("Password");
    s.type_text("abc");
    assert!(s.shows("Too short"));
    s.type_text("defgh");
    s.press(NamedKey::Backspace);
    assert!(
        !s.shows("Too short"),
        "on demand: not until it is asked for"
    );
    s.type_text("h");
    s.click("Large");
    assert!(!s.shows("Pick a size"));
    s.click("Again");
    s.type_text("abc");
    s.click("Order");
    assert!(s.shows("These are not the same") && s.shows("Large ones need the news"));
    s.click("News");
    s.click("Again");
    s.press(NamedKey::End);
    s.type_text("defgh");
    s.click("Code");
    select_all(&mut s);
    s.type_text("12-AB");
    s.click("Age");
    s.type_text("17");
    assert!(s.shows("From 18 to 99"));
    s.ui_mut().page.taken = true;
    s.update();
    assert!(
        s.shows("Ask your parents"),
        "the app's own error comes first"
    );
    s.ui_mut().page.taken = false;
    select_all(&mut s);
    s.type_text("18");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, 10);
}

#[test]
fn small_controls_say_what_is_wrong() {
    fn check<V: View>(mut s: Screen<V>, text: &str, set: impl Fn(&mut V, bool)) {
        assert!(!s.shows(text));
        set(s.ui_mut(), true);
        s.update();
        assert!(s.shows(text));
        let out = s.read_out();
        let told = |l: &&str| l.contains("\"Told\"") && l.contains(text);
        assert_eq!(out.lines().filter(told).count(), 1, "{out}");
        let below = label(&s, text).y > label(&s, "Told").y;
        assert!(below, "under its text");
    }
    let mut s = checkbox::screen();
    s.ui_mut().page.more = true;
    s.update();
    check(s, "Check it", |v, bad| v.page.bad = bad);
    check(radio::screen(), "Pick it", |v, bad| v.page.bad = bad);
    check(toggle::screen(), "Has to be on", |v, bad| v.page.bad = bad);
    let s = number_input::screen();
    assert!(s.shows("In pairs"));
    check(s, "Not odd", |v, bad| v.page.odd_one = bad);
}

#[test]
fn an_option_group_shows_a_list() {
    let mut s = option_group::screen();
    s.click("Order");
    assert!(
        s.shows("This is needed") && s.shows("Take one"),
        "{:?}",
        s.texts()
    );
    s.click("Medium");
    assert_eq!(s.ui().page.size, "", "disabled");
    s.click("Large");
    assert_eq!((s.ui().page.size.as_str(), s.ui().page.changed), ("l", 1));
    assert!(!s.shows("This is needed"));
    // From the picked one, over the disabled one.
    s.press(NamedKey::Tab);
    s.press_with(ruvi::ModifiersState::SHIFT, NamedKey::Tab.into());
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::Space);
    assert_eq!(s.ui().page.size, "s");

    // Other names, and a number for the value.
    s.click("Linus");
    assert_eq!(s.ui().page.host, "3");
    s.click("Grace");
    assert_eq!(s.ui().page.host, "3", "away");
    let (ada, linus) = (label(&s, "Ada"), label(&s, "Linus"));
    assert!(ada.y == linus.y && ada.x < linus.x, "inline");
    assert_eq!(ada.size, 16.0, "lg");
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Not them"));
    s.ui_mut().page.off = true;
    s.update();
    s.click("Ada");
    assert_eq!(s.ui().page.host, "3", "all are off");

    s.click("Olives");
    assert!(s.ui().page.toppings[0].picked && !s.shows("Take one"));
    s.click("Basil");
    s.click("Capers");
    assert!(s.shows("Pick at most 2"), "{:?}", s.texts());
    s.click("Order");
    assert_eq!(s.ui().page.sent, 0);
    s.click("Olives");
    assert_eq!(s.ui().page.changed, 6);
    s.click_nth("Linus", 1);
    assert!(s.ui().page.people[2].invited && !s.ui().page.people[0].invited);
    s.click("Order");
    assert_eq!(s.ui().page.sent, 1);
    let out = s.read_out();
    assert!(!out.contains("text \"Size\""), "said once: {out}");
    for part in [
        "Size",
        "radiobutton \"Small\", checked",
        "checkbox \"Basil\", checked",
        "switch \"Linus\", checked",
    ] {
        assert!(out.contains(part), "{part}: {out}");
    }
}

#[test]
fn a_screen_reader_is_told_what_is_wrong() {
    let mut s = form::screen();
    s.click("Sign up");
    let out = s.read_out();
    let name = out.lines().find(|l| l.contains("Name")).unwrap_or_default();
    assert!(name.contains("This is needed"), "{out}");
}

#[test]
fn input() {
    let mut s = input::screen();
    assert!(s.shows("Name") && s.shows("Ada"), "label and placeholder");
    s.click("Name");
    s.type_text("Grace Hopper");
    assert_eq!(s.ui().page.name, "Grace Ho", "maxlength falls through");
    assert!(!s.shows("Ada"));
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.sent, 1);

    s.click("Password");
    s.type_text("abc");
    assert_eq!(s.ui().page.secret, "abc");
    assert!(!s.shows("abc") && s.shows("•••"), "{:?}", s.texts());

    let height = |s: &Screen<input::UiState>, id: &str| by_id(s, id)[0].rect[3];
    assert_eq!(height(&s, "dense"), 42.0);
    assert_eq!(height(&s, "bound"), 42.0, "no label yet");
    s.ui_mut().page.what = "Zip".into();
    s.update();
    assert!(s.shows("Zip"));
    assert_eq!(height(&s, "bound"), 52.0, "room for the label");
}

#[test]
fn an_input_says_what_is_wrong() {
    let mut s = input::screen();
    let bottom = |s: &Screen<input::UiState>, id: &str| by_id(s, id)[0].rect[3];
    assert!(s.shows("Before tax") && s.shows("0 / 6") && s.shows("$") && s.shows("each"));
    let tall = bottom(&s, "price");
    s.click("Price");
    s.type_text("12.5x");
    assert_eq!(s.ui().page.price, "12.5", "only a number");
    assert!(s.shows("4 / 6"));

    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Before tax"), "no message: the hint");
    s.ui_mut().page.why = "Too low".into();
    s.update();
    assert!(s.shows("Too low") && !s.shows("Before tax"));
    assert_eq!(bottom(&s, "price"), tall, "nothing moves");
    assert!(near(label(&s, "Too low").y, label(&s, "4 / 6").y));
    let out = s.read_out();
    let said = "textinput \"Price\" = \"12.5\", invalid, focused (Too low)";
    assert!(out.contains(said), "{out}");
    let red = input::colors::NEGATIVE;
    assert_eq!(label(&s, "Price").color, red);

    // Emptied with its button, it keeps the keyboard.
    let before = s.ui().page.changed;
    s.reader_press("Clear");
    let page = &s.ui().page;
    assert_eq!(
        (&*page.price, page.cleared, page.changed),
        ("", 1, before + 1)
    );
    s.click("Price");
    s.type_text("7");
    assert!(s.read_out().contains("button \"Clear\""));
    let clear = s.read_out().matches("\"Clear\"").count();
    s.ui_mut().page.price.clear();
    s.update();
    assert_eq!(
        s.read_out().matches("\"Clear\"").count(),
        clear - 1,
        "nothing to empty"
    );
}

#[test]
fn an_input_can_hide_its_hint_and_its_text() {
    let mut s = input::screen();
    let height = |s: &Screen<input::UiState>| by_id(s, "mail")[0].rect[3];
    assert!(!s.shows("Work"));
    let low = height(&s);
    s.click("Mail");
    s.type_text("ab");
    assert!(s.shows("Work"), "while it has the keyboard");
    assert!(height(&s) > low);
    assert!(s.shows("••"));
    s.click("Show");
    assert!(s.shows("ab"), "a button in a slot");
    assert_eq!(s.ui().focused_input(), Some("page.mail"));
    s.type_text("c");
    assert_eq!(s.ui().page.mail, "abc", "it goes on where it was");
    s.click("Name");
    assert!(!s.shows("Work"));
}

#[test]
fn a_read_only_input_only_selects() {
    let mut s = input::screen();
    assert_eq!(
        s.read_out().matches("\"Clear\"").count(),
        1,
        "it can be emptied"
    );
    s.ui_mut().page.locked = true;
    s.update();
    assert_eq!(s.read_out().matches("\"Clear\"").count(), 0);
    s.click("Fixed");
    s.type_text("x");
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().page.fixed, "fixed");
    assert!(
        s.read_out()
            .contains("\"Fixed\" = \"fixed\", read-only, focused"),
        "{}",
        s.read_out()
    );
}

#[test]
fn inputs_look_as_asked() {
    use input::colors::{INFO, LINE_FIELD, SURFACE_2};
    let mut s = input::screen();
    // The frame: the biggest box in the field that draws something.
    let frame = |s: &Screen<input::UiState>, id: &str| {
        let own = by_id(s, id)[0].bounds();
        let all = by_id(s, id).iter().take(4);
        *all.filter(|b| own.contains(b.rect[0] + 1.0, b.rect[1] + 1.0) && b.rect[2] > 300.0)
            .find(|b| b.bg_color_start[3] > 0.0 || b.extra[0] > 0.0)
            .unwrap_or(&by_id(s, id)[0])
    };
    let outlined = frame(&s, "outlined");
    assert_eq!((outlined.bg_color_start[3], outlined.extra[0]), (0.0, 1.0));
    assert_eq!(outlined.border_color, LINE_FIELD);
    assert_eq!(label(&s, "Outlined").color, INFO);
    assert_eq!(frame(&s, "filled").extra[0], 0.0);
    assert_ne!(
        frame(&s, "filled").bg_color_start,
        SURFACE_2,
        "its own background"
    );
    s.click("Standout");
    s.settle();
    assert_eq!(frame(&s, "standout").bg_color_start, INFO);
    s.click("Outlined");
    s.settle();
    assert_eq!(frame(&s, "outlined").border_color, input::colors::PRIMARY);
    assert_eq!(frame(&s, "borderless").extra[0], 0.0);
}

/// Every field has the border that is made to be seen, in light mode too: with
/// a hint, an error or rules it is drawn by another box than without.
#[test]
fn all_fields_have_the_same_border() {
    fn border<V: View>(s: &Screen<V>, text: &str) -> [f32; 4] {
        let t = label(s, text);
        let has =
            |b: &&ruvi::BoxInstance| b.extra[0] > 0.0 && b.bounds().contains(t.x + 1.0, t.y + 4.0);
        let around = s.drawn().iter().filter(has);
        let size = |b: &&ruvi::BoxInstance| (b.rect[2] * b.rect[3]) as i32;
        around.min_by_key(size).expect("a border").border_color
    }
    for mode in [ruvi::theme::Mode::Light, ruvi::theme::Mode::Dark] {
        ruvi::theme::set(mode);
        let mut found = Vec::new();
        let mut look = |what: &'static str, color| found.push((what, color));
        let mut s = input::screen();
        s.leave();
        look("input", border(&s, "Name"));
        look("with a hint", border(&s, "Price"));
        look("outlined", border(&s, "Outlined"));
        let mut s = form::screen();
        ruvi::validate("signup"); // the first one has the keyboard
        s.settle();
        look("with rules", border(&s, "Email"));
        let mut s = number_input::screen();
        s.settle();
        look("number-input", border(&s, "−"));
        let mut s = date::screen();
        s.settle();
        look("date", border(&s, "Leaving"));
        look("date with a hint", border(&s, "Back"));
        let mut s = textarea::screen();
        s.settle();
        look("textarea", border(&s, "Message"));
        let want = ruvi::theme::color("line-field").expect("a token");
        for (what, color) in found {
            let off = color.iter().zip(want).map(|(a, b)| (a - b).abs());
            assert!(
                off.fold(0.0, f32::max) < 0.01,
                "{mode:?}, {what}: {color:?}, not {want:?}"
            );
        }
    }
}

#[test]
fn inputs_work_in_rows_and_on_a_phone() {
    let mut s = input::screen();
    let line = |t: &str| input::Line { text: t.into() };
    s.ui_mut().page.rows = vec![line("one"), line("two")];
    s.resize(320.0, 1400.0);
    s.click("two");
    s.press(NamedKey::End);
    s.type_text("s");
    assert_eq!(s.ui().page.rows[1].text, "twos");
    let clears = s.read_out().matches("\"Clear\"").count();
    assert_eq!(clears, 3, "a button per row");
    s.reader_press("Clear");
    // A long text stays in its field, before what follows it.
    s.click("Price");
    s.ui_mut().page.price = "1234567890".repeat(12);
    s.ui_mut().page.busy = true;
    s.update();
    let end = label(&s, "each").x;
    let text = s
        .ui()
        .texts()
        .iter()
        .find(|t| t.text.starts_with("1234"))
        .expect("it");
    assert!(
        text.clip.map_or(f32::MAX, |c| c.x + c.w) <= end,
        "{:?} {end}",
        text.clip
    );
    s.check();
}

#[test]
fn a_mask_adds_its_own_and_takes_what_fits() {
    let mut s = input::screen();
    assert!(s.shows("Day first"));
    s.click("Day");
    s.type_text("3x1");
    assert_eq!(s.ui().page.masks.day, "31/");
    s.type_text("12/2026");
    assert_eq!(s.ui().page.masks.day, "31/12/2026");
    assert!(s.shows("31/12/2026"), "{:?}", s.texts());
    let changed = s.ui().page.masks.changed;
    s.type_text("5x");
    assert_eq!(s.ui().page.masks.changed, changed, "nothing more fits");
    // Deleting goes over the mask's own.
    for _ in 0..6 {
        s.press(NamedKey::Backspace);
    }
    assert_eq!(s.ui().page.masks.day, "31/");
    // Undo gives back the text and the caret.
    let ctrl = |s: &mut Screen<input::UiState>, c: &str| {
        s.press_with(
            ruvi::ModifiersState::CONTROL,
            ruvi::Key::Character(c.into()),
        );
    };
    ctrl(&mut s, "z");
    assert_eq!(s.ui().page.masks.day, "31/1");
    for _ in 0..5 {
        ctrl(&mut s, "z");
    }
    assert_eq!(s.ui().page.masks.day, "31/12/2026");
    s.type_text("9");
    assert_eq!(s.ui().page.masks.day, "31/12/2026", "at the end again");
    ctrl(&mut s, "a");
    ctrl(&mut s, "c");
    assert_eq!(s.clipboard(), Some("31/12/2026"));
    ctrl(&mut s, "x");
    assert_eq!(s.ui().page.masks.day, "");
    assert!(s.shows("Day first"));
    s.click("Code");
    s.type_text("no 5-1-1999");
    ctrl(&mut s, "a");
    ctrl(&mut s, "c");
    s.click("Day");
    ctrl(&mut s, "v");
    assert_eq!(s.ui().page.masks.day, "51/19/99", "what fits of a paste");
    // An input method, and a screen reader.
    ctrl(&mut s, "a");
    s.ime_commit("0102");
    assert_eq!(s.ui().page.masks.day, "01/02/");
    s.reader_set("Day", "2412");
    assert_eq!(s.ui().page.masks.day, "24/12/");
    assert!(
        s.read_out().contains("textinput \"Day\" = \"24/12/\""),
        "{}",
        s.read_out()
    );
    // What the app sets is shown in the mask too.
    s.ui_mut().page.masks.day = "01012030".into();
    s.update();
    assert!(s.shows("01/01/2030"));
    s.check();
}

#[test]
fn a_mask_can_be_filled_and_left_out_of_the_model() {
    let mut s = input::screen();
    assert!(s.shows("(___) ___ - ____") && !s.shows("Never"));
    s.click("(___) ___ - ____");
    let caret = |s: &mut Screen<input::UiState>| {
        let editing = ruvi::View::editing(s.ui_mut());
        editing.expect("it has the keyboard").sel.caret
    };
    assert_eq!(caret(&mut s), 1, "at the first empty place");
    s.type_text("5551");
    assert_eq!(s.ui().page.masks.phone, "5551");
    assert!(s.shows("(555) 1__ - ____"), "{:?}", s.texts());
    assert!(s.shows("(555) 1"), "masked()");
    assert_eq!(caret(&mut s), 7);
    s.press(NamedKey::End);
    assert_eq!(caret(&mut s), 7, "not in the empty places");
    s.press(NamedKey::Home);
    s.press(NamedKey::Delete);
    assert_eq!(s.ui().page.masks.phone, "551");
    // Only to select while it is locked.
    s.ui_mut().page.locked = true;
    s.update();
    s.type_text("9");
    s.press(NamedKey::Delete);
    assert_eq!(s.ui().page.masks.phone, "551");
    s.press(NamedKey::End);
    assert_eq!(caret(&mut s), 6);
}

#[test]
fn a_mask_is_filled_from_the_right() {
    let mut s = input::screen();
    s.click("Amount");
    assert!(s.shows("0.00"));
    for (typed, want) in [
        ("1", "0.01"),
        ("2", "0.12"),
        ("3", "1.23"),
        ("4567", "12345.67"),
    ] {
        s.type_text(typed);
        assert_eq!(s.ui().page.masks.amount, want);
        assert!(s.shows(want), "{:?}", s.texts());
    }
    s.press(NamedKey::Backspace);
    assert_eq!(s.ui().page.masks.amount, "1234.56");
    s.press(NamedKey::Home);
    s.press(NamedKey::Delete);
    assert_eq!(s.ui().page.masks.amount, "234.56");
}

#[test]
fn a_mask_follows_the_state_and_works_on_any_box() {
    let mut s = input::screen();
    s.click("Code");
    s.type_text("a b1");
    assert_eq!(s.ui().page.masks.code, "a b1", "without a mask");
    s.ui_mut().page.masks.shape = "A-#".into();
    s.update();
    assert!(s.shows("A-1"), "{:?}", s.texts());
    s.ui_mut().page.shown = true;
    s.update();
    assert!(s.shows("•••"), "a password with a mask");
    // A box of one's own.
    assert!(s.shows("·· ··"));
    s.click("·· ··");
    s.type_text("ab1");
    assert_eq!(s.ui().page.masks.own, "AB 1");
    assert!(s.shows("AB 1·"));
    // One that is told what was typed.
    s.click("Told");
    s.type_text("0930");
    assert_eq!(s.ui().page.masks.told, "09:30");
    // In rows, with the row's own mask.
    let line = |t: &str| input::Line { text: t.into() };
    s.ui_mut().page.masks.rows = vec![line("a1"), line("")];
    s.update();
    assert!(s.shows("a-1"), "{:?}", s.texts());
    s.reader_set("Part", "b2");
    assert_eq!(s.ui().page.masks.rows[0].text, "b-2");
    s.check();
}

#[test]
fn field_frame() {
    let mut s = field_frame::screen();
    s.click("Tag");
    s.type_text("new");
    assert_eq!(s.ui().page.tag, "new");
    let texts = ["Pick", "is", "red", "now", "1 / 2"];
    assert!(texts.iter().all(|t| s.shows(t)), "{:?}", s.texts());
    assert!(!s.shows("Any"));
    s.click("red");
    assert!(
        s.ui().page.open && s.shows("Any"),
        "the hint while it is in use"
    );
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Not that") && !s.shows("Any"));
    s.reader_press("Clear");
    assert_eq!(s.ui().page.cleared, 1);
    assert!(s.ui().page.open, "not a click on the field");
    // Of several lines, its corners stay those of one, off the label.
    let grown = by_id(&s, "grown")[0].rect;
    let inside = |b: &&BoxInstance| b.rect[3] > 90.0 && b.rect[1] >= grown[1] - 0.5;
    let mut round = s.ui().boxes().iter().filter(inside).map(|b| b.style[0]);
    assert!(grown[3] > 90.0 && round.any(|r| r == 26.0));
}

#[test]
fn textarea() {
    let mut s = textarea::screen();
    let empty = by_id(&s, "area")[0].rect[3];
    assert!(empty > 80.0, "four lines tall: {empty}");
    let (name, hint) = (label(&s, "Message"), label(&s, "Say hi"));
    let gap = hint.y - (name.y + name.size * 1.3);
    assert!(gap < 6.0, "the placeholder is on the first line: {gap}");
    s.click("Say hi");
    for _ in 0..6 {
        s.type_text("x");
        s.press(NamedKey::Enter);
    }
    assert_eq!(s.ui().page.body, "x\nx\nx\nx\nx\nx\n");
    assert!(
        by_id(&s, "area")[0].rect[3] > empty,
        "it grows with its text"
    );

    s.click("Note");
    s.type_text("a");
    s.press(NamedKey::Enter);
    s.type_text("b");
    s.press_with(ruvi::ModifiersState::CONTROL, NamedKey::Enter.into());
    let page = &s.ui().page;
    assert_eq!((&*page.note, page.changed, page.sent), ("a\nb", 3, 1));
    assert!(s.shows("3 / 20") && s.shows("Two lines"));
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Too rude") && !s.shows("Two lines"));
    s.reader_press("Clear");
    assert_eq!((&*s.ui().page.note, s.ui().page.cleared), ("", 1));
    s.ui_mut().page.locked = true;
    s.type_text("c");
    assert_eq!(s.ui().page.note, "", "read-only");
}

#[test]
fn field() {
    let mut s = field::screen();
    assert_eq!(s.texts(), ["Email", "control", "Work address"]);
    s.ui_mut().page.bad = true;
    s.update();
    assert_eq!(s.texts(), ["Email", "control", "Not an email"]);
    s.ui_mut().page.bad = false;
    s.ui_mut().page.silent = true;
    s.update();
    assert_eq!(
        s.texts()[3..],
        ["Code", "control", "Six digits"],
        "no message: the hint"
    );
}

#[test]
fn checkbox() {
    let mut s = checkbox::screen();
    assert_eq!(s.texts(), ["Sync", "Off"], "no check mark");
    s.click("Sync");
    assert!(s.ui().page.on);
    assert_eq!(s.texts().len(), 3, "a check mark");
    let filled = checkbox::colors::PRIMARY;
    let mut boxes = s.ui().boxes().iter();
    let tick = boxes.find(|b| b.bg_color_start == filled).expect("filled");
    assert_eq!(tick.border_color, filled, "to its edge");
    s.click("Sync");
    assert!(!s.ui().page.on);

    s.ui_mut().page.more = true;
    s.update();
    let tall = |s: &Screen<checkbox::UiState>, t: &str| around(s, t).rect[3];
    assert!(tall(&s, "Red") < tall(&s, "Sync"), "dense");
    s.click("Red");
    let mut boxes = s.ui().boxes().iter();
    assert!(boxes.any(|b| b.bg_color_start == checkbox::colors::NEGATIVE));

    // Some of the list: a dash, and a click takes all of it.
    s.ui_mut().page.some = true;
    s.update();
    assert!(
        s.read_out()
            .contains("checkbox \"All\", not checked (partly checked)"),
        "{}",
        s.read_out()
    );
    s.click("All");
    assert!(s.ui().page.all, "a click checks it");
    s.ui_mut().page.some = false;
    s.update();
    s.click("All");
    assert!(!s.ui().page.all);
    s.click("Heart");
    let (text, heart) = (label(&s, "Heart"), label(&s, "\u{f004}"));
    assert!(text.x < heart.x, "left-label");
    s.click("In a slot");
    assert!(s.ui().page.kept);

    let line = |name: &str| checkbox::Line {
        name: name.into(),
        on: false,
    };
    s.ui_mut().page.rows = vec![line("one"), line(&"long ".repeat(30))];
    s.resize(320.0, 900.0);
    s.click("one");
    s.press(NamedKey::Tab);
    s.press(NamedKey::Space);
    let on: Vec<bool> = s.ui().page.rows.iter().map(|r| r.on).collect();
    assert_eq!(on, [true, true], "a click and Space, in rows");
    s.check();
}

#[test]
fn toggle() {
    let mut s = toggle::screen();
    let on = |s: &Screen<toggle::UiState>| {
        let primary = toggle::colors::PRIMARY;
        s.ui().boxes().iter().any(|b| b.bg_color_start == primary)
    };
    assert!(!on(&s));
    s.click("Dark mode");
    assert!(s.ui().page.on && on(&s), "on, in its color");
    s.click("Dark mode");
    assert!(!s.ui().page.on && !on(&s));
    s.click("Alarm");
    let mut boxes = s.ui().boxes().iter();
    assert!(boxes.any(|b| b.bg_color_start == toggle::colors::NEGATIVE));
    let icons: Vec<String> = s.texts().iter().map(|t| t.to_string()).collect();
    s.click("Night");
    assert!(s.ui().page.night);
    assert_ne!(icons, s.texts(), "its icon follows it");
    let track = |s: &Screen<toggle::UiState>, id| by_id(s, id)[1];
    assert_eq!(track(&s, "night").rect[2..], [58.0, 32.0]);
    s.settle();
    let knob = by_id(&s, "night")
        .iter()
        .find(|b| b.rect[2..] == [24.0, 24.0]);
    let end = |b: &ruvi::BoxInstance| b.rect[0] + b.rect[2];
    assert_eq!(end(knob.expect("a knob")) + 4.0, end(&track(&s, "night")));
    assert!(track(&s, "fast").bg_color_start[3] > 0.2, "keep-color");
    s.click("In a slot");
    assert!(s.ui().page.fast);
}

#[test]
fn radio() {
    let mut s = radio::screen();
    s.click("Large");
    assert_eq!(s.ui().page.size, "l");
    s.click("Small");
    assert_eq!(s.ui().page.size, "s", "one of the set");
    let dot = |s: &Screen<radio::UiState>| {
        let (ring, dot) = (by_id(s, "red")[1], by_id(s, "red")[2]);
        assert_eq!(ring.border_color, radio::colors::NEGATIVE);
        (dot.rect[2], dot.bg_color_start)
    };
    assert_eq!(dot(&s).0, 0.0, "empty");
    s.click("Red");
    assert_eq!(dot(&s), (8.0, radio::colors::NEGATIVE));
    s.click("Huge");
    assert_eq!(s.ui().page.size, "xl");
    let ring = by_id(&s, "big")[1];
    assert_eq!((ring.rect[2], ring.rect[3]), (28.0, 28.0));
    assert!(label(&s, "Huge").x < ring.rect[0], "left-label");
    assert_eq!(ring.border_color, radio::colors::PRIMARY);
    s.click("Star");
    assert!(s.shows("\u{f005}"));
    assert_eq!(by_id(&s, "big")[1].border_color, radio::colors::FAINT);
    s.click("In a slot");
    assert_eq!(s.ui().page.size, "slot");
    let out = s.read_out();
    assert_eq!(out.matches(", checked").count(), 1, "one of the set: {out}");
}

#[test]
fn number_input() {
    let mut s = number_input::screen();
    assert!(s.shows("Quantity") && s.shows("0"));
    for want in [1, 2, 3, 3] {
        s.click("+");
        assert_eq!(s.ui().page.qty, want, "up to max");
    }
    for want in [2, 1, 1] {
        s.click("−");
        assert_eq!(s.ui().page.qty, want, "down to min");
    }
    for tenths in 1..=12 {
        s.click_nth("+", 1);
        let want = format!("{}", tenths as f32 / 10.0);
        assert!(s.shows(&want), "{want} in {:?}", s.texts());
    }

    // Typed: it counts when the field is left, within the limits.
    let mut s = number_input::screen();
    s.click("2.5");
    s.press_with(
        ruvi::ModifiersState::CONTROL,
        ruvi::Key::Character("a".into()),
    );
    s.type_text("7,25x");
    assert!(s.shows("7,25"), "{:?}", s.texts());
    assert_eq!(s.ui().page.weight, 2.5, "not yet");
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.weight, 7.25);
    s.press(NamedKey::ArrowUp);
    assert_eq!(s.ui().page.weight, 8.25, "Up steps while typing");
    assert!(s.shows("8.25"));
    s.press_with(
        ruvi::ModifiersState::CONTROL,
        ruvi::Key::Character("a".into()),
    );
    s.type_text("999");
    s.press(NamedKey::Tab);
    assert_eq!(s.ui().page.weight, 100.0, "no more than max");
    for (typed, want) in [("-", 100.0), ("", 100.0), ("1.2.3", 100.0), ("-99", -10.0)] {
        s.reader_set("Weight", typed);
        s.press(NamedKey::Tab);
        assert_eq!(s.ui().page.weight, want, "{typed:?}");
    }
    assert!(s.shows("~") && s.shows("kg"));

    s.click("4");
    s.type_text("5");
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::Enter);
    assert_eq!(s.ui().page.fixed, 4.0, "read-only");

    // min over max: it stays usable, at max.
    s.click("50");
    s.press(NamedKey::ArrowUp);
    assert_eq!(s.ui().page.odd, 5.0);
    s.ui_mut().page.bad = true;
    s.update();
    assert_eq!(s.read_out().matches("invalid").count(), 1);
    let out = s.read_out();
    assert!(out.contains("textinput \"Weight\" = \"-10\""), "{out}");
}

#[test]
fn search() {
    let mut s = search::screen();
    s.click("Find");
    s.type_text("milk");
    assert_eq!(s.ui().page.query, "milk");
    assert!(!s.shows("Find"));
    let [x, y, w, h] = around(&s, "milk").rect;
    s.click_at(x + w + 20.0, y + h / 2.0);
    assert_eq!(s.ui().page.query, "");
    assert!(s.shows("Find"), "{:?}", s.texts());
    assert_eq!(s.ui().page.found, 5, "clearing it is a change too");
    assert_eq!(s.ui().page.cleared, 1);
    s.type_text("ham");
    assert_eq!(s.ui().page.query, "ham", "it kept the keyboard");

    // Read-only: the text stays, and there is no button to empty it.
    s.click("old");
    s.type_text("x");
    assert_eq!(s.ui().page.fixed, "old");
    assert_eq!(s.read_out().matches("Clear").count(), 1);
    assert!(s.shows("In:") && s.shows("here"), "the slots");
}

#[test]
fn rating() {
    let mut s = rating::screen();
    let star = s.texts()[0].to_string();
    assert_eq!(s.count(&star), 15, "three of five");
    s.click_nth(&star, 3);
    assert_eq!(s.ui().page.stars, 4);
    let lit = s.ui().texts().iter();
    let lit = lit.filter(|t| t.color == rating::colors::WARNING).count();
    assert_eq!(lit, 4);
    s.click_nth(&star, 0);
    assert_eq!(s.ui().page.stars, 1);
    s.click_nth(&star, 0);
    assert_eq!(s.ui().page.stars, 0, "clicking the last lit one clears it");
    s.click_nth(&star, 6);
    assert_eq!((s.ui().page.stars, s.ui().page.hearts), (0, 2));
    let red = s.ui().texts().iter();
    let red = red.filter(|t| t.color == rating::colors::NEGATIVE).count();
    assert_eq!(red, 2, "color");

    let mut s = rating::screen();
    let out = s.read_out();
    assert!(out.contains("radiogroup \"Average\", read-only"), "{out}");
    assert_eq!(s.count("\u{f004}"), 3, "three and a half");
    assert_eq!(s.count("\u{f123}"), 1);
    s.click_nth("\u{f08a}", 0);
    assert_eq!(s.ui().page.average, 3.5, "read-only");

    // Ten: the second is lit, and stays when it is clicked.
    let ten = |s: &mut Screen<rating::UiState>, k: usize| {
        let dots = s.texts().iter().filter(|t| **t == "\u{f111}").count();
        assert_eq!(dots, 10);
        s.click_nth("\u{f111}", k);
        s.ui().page.kept
    };
    assert_eq!(ten(&mut s, 1), 2, "no-reset");
    for (key, want) in [
        (NamedKey::ArrowRight, 3),
        (NamedKey::ArrowUp, 4),
        (NamedKey::ArrowLeft, 3),
        (NamedKey::End, 10),
        (NamedKey::ArrowRight, 10),
        (NamedKey::Home, 1),
    ] {
        s.press(key);
        assert_eq!(s.ui().page.kept, want, "{key:?}");
    }
}

#[test]
fn date() {
    let mut s = date::screen();
    s.click("2024-02-29");
    assert!(s.shows("February 2024"));
    // From Monday 29 January to Sunday 3 March.
    assert_eq!((s.count("29"), s.count("3"), s.count("31")), (2, 2, 1));
    let day = |s: &Screen<date::UiState>, d: &str| label(s, d).clone();
    let (monday, thursday) = (label(&s, "Mo").x, label(&s, "Th").x);
    assert!(
        (day(&s, "5").x - monday).abs() < 10.0,
        "the 5th is a Monday"
    );
    assert!((day(&s, "8").x - thursday).abs() < 10.0);
    assert_eq!(around(&s, "8").bg_color_start, CLEAR);
    assert_eq!(day(&s, "31").color, date::colors::FAINT, "of January");
    s.press(NamedKey::Tab);
    s.press(NamedKey::PageDown);
    assert!(s.shows("March 2024"));
    s.press(NamedKey::PageUp);
    s.press(NamedKey::PageUp);
    s.press(NamedKey::PageUp);
    assert!(s.shows("December 2023"), "over the new year");
    s.click("25");
    assert_eq!(s.ui().page.leaves, "2023-12-25");
    assert!(!s.shows("December 2023"), "closed");
    s.click("2023-12-25");
    let red = date::colors::NEGATIVE;
    assert_eq!(around(&s, "25").bg_color_start, red, "the one picked");
    s.press(NamedKey::Escape);

    // An empty one opens at this month, and takes no nonsense.
    for text in ["", "soon", "2024-13-40"] {
        s.ui_mut().page.any = text.into();
        s.update();
        s.click(if text.is_empty() { "YYYY-MM-DD" } else { text });
        assert!(s.shows("Mo") && s.shows("15"), "{text}");
        s.press(NamedKey::Escape);
    }
    s.click("Off");
    assert!(!s.shows("Mo"));
}

/// Every day for 400 years is the one after the day before, in the right
/// weekday column.
#[test]
fn a_date_stays_within_its_limits() {
    let mut s = date::screen();
    let back = |s: &Screen<date::UiState>| s.ui().page.back.clone();
    s.click("2024-01-31");
    assert!(label(&s, "Su").x < label(&s, "Mo").x, "Sunday first");
    // The arrows work as soon as it is open.
    // Month ends: a day that the next month hasn't becomes its last.
    s.press(NamedKey::ArrowUp);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::PageDown);
    s.press(NamedKey::Enter);
    assert_eq!(back(&s), "2024-02-29", "a leap year");
    s.click("Back"); // the other one shows this day too
    s.press(NamedKey::Tab);
    s.press(NamedKey::ArrowRight);
    assert!(s.shows("March 2024"), "{:?}", s.texts());
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(back(&s), "2024-03-10", "not past max");
    s.click("2024-03-10");
    s.click("20");
    assert!(s.shows("March 2024"), "that day can't be picked");
    s.press(NamedKey::PageDown);
    assert!(s.shows("March 2024"), "nor any later month be seen");
    for _ in 0..4 {
        s.press(NamedKey::PageUp);
    }
    assert!(s.shows("December 2023"));
    // The first of each is of November.
    s.click_nth("29", 1);
    assert_eq!(back(&s), "2024-03-10");
    s.click_nth("30", 1);
    assert_eq!(back(&s), "2023-12-30");

    // Out of the limits, it opens where it is, and can go back to them.
    s.ui_mut().page.back = "2030-05-05".into();
    s.update();
    s.click("2030-05-05");
    assert!(s.shows("May 2030"));
    s.press(NamedKey::Escape);
    s.reader_press("Clear");
    assert_eq!((&*back(&s), s.ui().page.cleared), ("", 1));
    s.click("Back");
    assert!(s.shows("March 2024"), "the nearest month: {:?}", s.texts());
    s.press(NamedKey::Escape);
    s.click("Fixed");
    assert!(!s.shows("Mo"), "read-only");
    assert!(!s.shows("Too late"));
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Too late"));
    s.resize(320.0, 900.0);
    s.click("Back");
    s.check();
}

#[test]
fn a_date_can_be_a_range() {
    let mut s = date::screen();
    let stay = |s: &Screen<date::UiState>| s.ui().page.stay.clone();
    s.click("2024-02-10 – 2024-02-13");
    assert!(s.shows("February 2024"));
    let out = s.read_out();
    for day in 9..=14 {
        let picked = out.contains(&format!("\"2024-02-{day:02}\", selected"));
        assert_eq!(picked, (10..=13).contains(&day), "{day}: {out}");
    }
    // Between the ends there is a band, with round ends at them.
    let bands = |s: &Screen<date::UiState>, d: &str| {
        let t = label(s, d);
        let on = |b: &&ruvi::BoxInstance| {
            b.rect[2] == 18.0 && b.bounds().contains(t.x, t.y + 4.0)
                || b.rect[2] == 18.0 && b.bounds().contains(t.x + 9.0, t.y + 4.0)
        };
        s.drawn()
            .iter()
            .filter(|b| on(b) && b.bg_color_start[3] > 0.1)
            .count()
    };
    assert_eq!((bands(&s, "9"), bands(&s, "12")), (0, 2));
    // Backwards, over a month's end; nothing is set until the second click.
    s.click("20");
    assert_eq!(stay(&s), "2024-02-10/2024-02-13");
    s.hover("22");
    assert!(
        s.read_out().contains("\"2024-02-21\", selected"),
        "{}",
        s.read_out()
    );
    s.press(NamedKey::PageUp);
    assert!(s.shows("January 2024"));
    let changed = s.ui().page.changed;
    s.click("17");
    assert_eq!(stay(&s), "2024-01-17/2024-02-20");
    assert_eq!(s.ui().page.changed, changed + 1);
    assert!(!s.shows("January 2024"), "closed");
    // The same day twice is one day, and leaving half way changes nothing.
    s.click("2024-01-17 – 2024-02-20");
    s.click("9");
    s.press(NamedKey::Escape);
    assert_eq!(stay(&s), "2024-01-17/2024-02-20");
    s.click("2024-01-17 – 2024-02-20");
    s.click("9");
    s.click("9");
    assert_eq!(stay(&s), "2024-01-09");
    // By keyboard.
    s.click("Stay");
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::Enter);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert_eq!(stay(&s), "2024-01-10/2024-01-17");
    // Today only shows its month: a range needs two days.
    s.click("Stay");
    s.click("Today");
    assert_eq!(stay(&s), "2024-01-10/2024-01-17");
    assert!(s.shows("Mo") && !s.shows("January 2024"));
}

#[test]
fn a_date_can_be_several() {
    let mut s = date::screen();
    let days = |s: &Screen<date::UiState>| s.ui().page.days.clone();
    s.click("2024-03-05, 2024-03-20");
    assert!(s.shows("March 2024"));
    s.click("12");
    assert_eq!(
        days(&s),
        "2024-03-05,2024-03-12,2024-03-20",
        "in order, and open"
    );
    s.click("5");
    assert_eq!(days(&s), "2024-03-12,2024-03-20", "taken away");
    assert_eq!(around(&s, "20").bg_color_start, date::colors::PRIMARY);
    // The dots.
    let out = s.read_out();
    for day in [1, 2, 7, 8, 9, 10] {
        let marked = out.contains(&format!("\"2024-03-{day:02}\" (Marked)"));
        assert_eq!(marked, [2, 8, 9].contains(&day), "{day}: {out}");
    }
    let dots = s
        .drawn()
        .iter()
        .filter(|b| b.rect[2] == 4.0 && b.bg_color_start == date::colors::INFO);
    assert_eq!(dots.count(), 3);
    s.click("Today");
    assert!(
        days(&s).starts_with("2024-03-12,2024-03-20,2"),
        "{}",
        days(&s)
    );
    let had = days(&s);
    s.click("Today");
    assert_eq!(days(&s), had, "it is there already");
    s.click("Close");
    assert!(!s.shows("Mo"));

    // Several ranges: those that touch become one, a click takes one away.
    let trips = |s: &Screen<date::UiState>| s.ui().page.trips.clone();
    s.ui_mut().page.trips = "2024-03-20/2024-03-22,2024-03-05/2024-03-01".into();
    s.update();
    s.click("Trips");
    for d in ["10", "12"] {
        s.click(d);
    }
    let all = "2024-03-01/2024-03-05,2024-03-10/2024-03-12,2024-03-20/2024-03-22";
    assert_eq!(trips(&s), all);
    s.click("14");
    s.click("11");
    assert_eq!(
        trips(&s),
        "2024-03-01/2024-03-05,2024-03-10/2024-03-14,2024-03-20/2024-03-22"
    );
    s.click("21");
    assert_eq!(trips(&s), "2024-03-01/2024-03-05,2024-03-10/2024-03-14");
    s.press(NamedKey::Escape);
    s.resize(320.0, 1200.0);
    s.click("Trips");
    s.check();
}

#[test]
fn a_month_and_a_year_can_be_chosen() {
    let mut s = date::screen();
    s.click("1990-05-17");
    assert!(s.shows("1981 – 2000") && !s.shows("Mo"), "years first");
    s.reader_press("Earlier years");
    assert!(s.shows("1961 – 1980"));
    s.reader_press("Later years");
    s.reader_press("Later years");
    s.reader_press("Later years");
    assert!(
        s.shows("2021 – 2040") || s.shows("2001 – 2020"),
        "{:?}",
        s.texts()
    );
    s.reader_press("Earlier years");
    s.reader_press("Earlier years");
    s.reader_press("Earlier years");
    s.reader_press("Later years");
    s.click("1984");
    assert!(s.shows("1984") && s.shows("Feb"), "then the months");
    s.click("Feb");
    assert!(s.shows("February 1984"), "then the days");
    s.click("29");
    assert_eq!(s.ui().page.born, "1984-02-29");
    // From the days to the months to the years, by the title, with keys.
    s.click("Leaving");
    s.click("February 2024");
    assert!(s.shows("Jan") && s.shows("2024"));
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::ArrowRight);
    s.press(NamedKey::ArrowDown);
    s.press(NamedKey::Enter);
    assert!(s.shows("June 2024"), "{:?}", s.texts());
    s.click("June 2024");
    s.click("2024");
    assert!(s.shows("2021 – 2040"));
    s.click("2021 – 2040");
    assert!(s.shows("June 2024"));
    s.press(NamedKey::Escape);
    assert_eq!(s.ui().page.leaves, "2024-02-29");
    // What has no day to pick can't be chosen.
    s.click("Born");
    s.reader_press("Later years");
    s.reader_press("Later years");
    s.click("2025");
    assert!(s.shows("2021 – 2040"), "off");
    s.click("2024");
    s.click("Jul");
    assert!(s.shows("Jul"), "off");
    s.click("Jun");
    assert!(s.shows("June 2024"));
}

#[test]
fn today_and_now_are_on_the_clock_here() {
    let mut s = date::screen();
    s.click("Now");
    s.click("Today");
    let (day, _) = ruvi::__now();
    let mut cal = date::RuviDate::default();
    cal.show();
    assert_eq!(
        &s.ui().page.any[..7],
        format!("{:04}-{:02}", cal.year, cal.month)
    );
    assert!(day > 20_000 && !s.shows("Mo"));
    s.click("Now");
    let shown = format!("\"{}\", selected", s.ui().page.any);
    assert!(s.read_out().contains(&shown));
    s.press(NamedKey::Escape);
    s.click("Born");
    s.click("Today"); // after `max`
    assert_eq!(s.ui().page.born, "1990-05-17");

    let mut s = time::screen();
    s.click("12:05 AM");
    let minutes = || ruvi::__now().1 / 60;
    let before = minutes();
    s.click("Now");
    let set = &s.ui().page.half;
    let ok = [before, minutes()]
        .iter()
        .any(|m| *set == format!("{:02}:{:02}", m / 60, m % 60));
    assert!(ok && !s.shows("Set"), "{set}");
}

#[test]
fn a_time_can_have_two_halves() {
    let mut s = time::screen();
    s.click("12:05 AM");
    assert!(
        s.read_out().contains("radiobutton \"AM\", checked"),
        "{}",
        s.read_out()
    );
    s.click("PM");
    s.click("Set");
    assert_eq!(s.ui().page.half, "12:05");
    assert!(s.shows("12:05 PM"));
    s.click("Half");
    s.click("−"); // from 12 to 11
    s.click("Set");
    assert_eq!(s.ui().page.half, "23:05");
    assert!(s.shows("11:05 PM"));
    s.resize(320.0, 900.0);
    s.click("Half");
    s.click("AM");
    s.check();
    s.click("Set");
    assert_eq!(s.ui().page.half, "11:05");
}

#[test]
fn dates_are_right() {
    let mut cal = date::RuviDate {
        from: "1899-12-01".into(),
        ..Default::default()
    };
    cal.show();
    let mut last = String::new();
    for _ in 0..400 * 12 {
        cal.forward();
        let days = cal.weeks.iter().flat_map(|w| &w.days);
        let inside: Vec<_> = days.filter(|d| d.inside).collect();
        let (y, m) = (cal.year, cal.month);
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let long = match m {
            2 => 28 + usize::from(leap),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        assert_eq!(inside.len(), long, "{y}-{m}");
        assert_eq!(inside[0].text, format!("{y:04}-{m:02}-01"));
        assert!(inside[0].text > last);
        last = inside[long - 1].text.clone();
    }
    cal.from = "2026-12-22".into();
    cal.show();
    let tuesday = &cal.weeks[3].days[1];
    assert_eq!(tuesday.text, "2026-12-22");

    // Year 1 and 9999 are the ends, whatever is typed or asked for.
    for (from, by) in [("0001-01-31", -7.0), ("9999-12-01", 31.0)] {
        cal.from = from.into();
        cal.show();
        cal.step(by);
        cal.back();
        cal.year_back();
        cal.forward();
        cal.year_forward();
        assert!((1..=9999).contains(&cal.year), "{from}: {}", cal.year);
    }
    // Limits that make no sense are none.
    for limit in [
        "",
        "soon",
        "2024-13-40",
        "2023-02-29",
        "2024-1-1-1",
        "-5-1-1",
    ] {
        cal.limits(1.0, limit.into(), limit.into());
        cal.from = "2026-12-22".into();
        cal.show();
        assert!(cal.can_go_back && cal.can_go_on, "{limit}");
    }
    // A first day after the last: nothing can be picked, and it still opens.
    cal.limits(9.0, "2026-06-01".into(), "2026-01-01".into());
    cal.show();
    cal.step(1.0);
    assert!(!cal.ready());
}

#[test]
fn time() {
    let mut s = time::screen();
    s.click("14:30");
    assert!(s.shows("14") && s.shows("30"));
    s.click("+");
    s.click_nth("+", 1);
    s.click("Set");
    assert_eq!(s.ui().page.at, "15:45");
    s.ui_mut().page.at = "9:5 pm".into();
    s.update();
    s.click("9:5 pm");
    s.click("Set");
    assert_eq!(s.ui().page.at, "09:00", "what it can't read is 0");
    s.click("Off");
    assert!(!s.shows("Set"));

    // Seconds, and limits that what is set is held to.
    let mut s = time::screen();
    s.click("07:20:40");
    s.click("Set");
    assert_eq!(s.ui().page.early, "07:20:40");
    for (from, want) in [
        ("23:59:59", "12:00:00"),
        ("00:00", "06:30:00"),
        ("nan:inf:-3", "06:30:00"),
        ("7.5:8:9", "06:30:00"),
        ("99:99:99", "12:00:00"),
        ("11:59:60", "11:59:59"),
    ] {
        s.ui_mut().page.early = from.into();
        s.update();
        s.click(from);
        s.click("Set");
        assert_eq!(s.ui().page.early, want, "{from}");
    }
    s.reader_press("Clear");
    assert_eq!((&*s.ui().page.early, s.ui().page.cleared), ("", 1));
    assert!(s.shows("--:--:--") && !s.shows("Set"), "it didn't open");
    s.click("Fixed");
    assert!(!s.shows("Set"), "read-only");
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Too late"));
    s.resize(320.0, 900.0);
    s.click("Early");
    s.check();
}

/// `disable`: dimmed, and neither clicks, keys nor typing do anything.
#[test]
fn disabled_inputs() {
    macro_rules! off {
        ($($page:ident: $empty:expr,)*) => {$(
            let mut s = $page::screen();
            s.click("Off");
            s.type_text("a");
            s.press(NamedKey::ArrowUp);
            s.press(NamedKey::ArrowRight);
            assert_eq!(s.ui().page.off, $empty, stringify!($page));
            assert!(s.drawn().iter().any(|b| b.extra[2] == 0.5), "dimmed");
        )*};
    }
    off! {
        checkbox: false,
        toggle: false,
        radio: "",
        input: "",
        textarea: "",
        search: "",
    }
    let mut s = number_input::screen();
    let plus = s.count("+");
    s.click_nth("+", plus - 1);
    s.press(NamedKey::ArrowUp);
    assert_eq!(s.ui().page.off, 0.0);
    let mut s = rating::screen();
    let [x, y, w, h] = by_id(&s, "off")[0].rect;
    s.click_at(x + w / 2.0, y + h / 2.0);
    assert_eq!(s.ui().page.off, 0.0);
}

#[test]
fn color_picker() {
    let hex = |s: &Screen<color_picker::UiState>| ruvi::color::to_hex(s.ui().page.tint);
    let mut s = color_picker::screen();
    s.click("Tint");
    s.click("Set");
    assert_eq!(hex(&s), "#1e90ff", "opening and closing changes nothing");
    s.click("Tint");
    s.click("Hex");
    s.type_text("#22c55e");
    assert_eq!(hex(&s), "#1e90ff", "not until Set");
    s.click("Set");
    assert_eq!(hex(&s), "#22c55e");
    assert!(s.shows("#22c55e") && !s.shows("Set"));
    s.click("Tint");
    s.ui_mut().color_picker_1.brightness = 0.0;
    s.update();
    s.click("Set");
    assert_eq!(hex(&s), "#000000", "the sliders");
    s.click("Off");
    assert!(!s.shows("Set"));

    // How opaque it is stays, and can be changed.
    s.click("Glass");
    assert!(s.shows("Opacity"));
    s.click("Set");
    assert_eq!(ruvi::color::to_hex(s.ui().page.glass), "#1e90ff80");
    s.click("Glass");
    s.drag("Opacity", 0.0);
    s.click("Set");
    assert_eq!(ruvi::color::to_hex(s.ui().page.glass), "#1e90ff00");
    s.click("Glass");
    s.drag("Brightness", 0.0);
    s.drag("Opacity", 1.0);
    s.click("Set");
    assert_eq!(ruvi::color::to_hex(s.ui().page.glass), "#000000");
    s.click("Fixed");
    assert!(!s.shows("Set"), "read-only");
    s.ui_mut().page.bad = true;
    s.update();
    assert!(s.shows("Too bright"));
    s.resize(320.0, 900.0);
    s.click("Glass");
    s.check();
}

/// Files to drop, made anew: `a.png` with 10 bytes, `b.txt` with 600, `c.txt`
/// with 700, `d.pdf` with 300, `big.txt` with 2000, `e.PDF` with 20, and a
/// folder `f.txt`.
fn some_files(of: &str) -> impl Fn(&str) -> String {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(of);
    std::fs::create_dir_all(dir.join("f.txt")).unwrap();
    let sizes = [
        ("a.png", 10),
        ("b.txt", 600),
        ("c.txt", 700),
        ("d.pdf", 300),
        ("big.txt", 2000),
        ("e.PDF", 20),
    ];
    for (name, size) in sizes {
        std::fs::write(dir.join(name), vec![b'x'; size]).unwrap();
    }
    move |name| dir.join(name).display().to_string()
}

#[test]
fn a_file_can_be_chosen() {
    let at = some_files("chosen");
    let mut s = file::screen();
    assert!(s.shows("Choose a file") && s.shows("Choose files"));
    s.choose_files([at("a.png")]);
    s.click("Photo");
    s.settle();
    assert_eq!(s.ui().page.one, at("a.png"));
    assert_eq!((s.ui().page.changed, s.shows("a.png")), (1, true));
    // Cancelled.
    s.click("Photo");
    s.settle();
    assert_eq!(
        (s.ui().page.one.clone(), s.ui().page.changed),
        (at("a.png"), 1)
    );
    // Of another kind: it says so, and what was there stays.
    s.choose_files([at("b.txt")]);
    s.click("Photo");
    s.settle();
    assert_eq!(
        (s.ui().page.one.clone(), s.ui().page.changed),
        (at("a.png"), 1)
    );
    assert_eq!(
        (&*s.ui().page.refused, &*s.ui().page.reasons),
        (&*at("b.txt"), "accept")
    );
    assert!(s.shows("b.txt isn't of the right kind"));
    // By keyboard, and the message goes.
    s.choose_files([at("a.png")]);
    s.press(NamedKey::Tab);
    s.press_with(ruvi::ModifiersState::SHIFT, ruvi::Key::Named(NamedKey::Tab));
    s.press(NamedKey::Enter);
    s.settle();
    assert!(!s.shows("b.txt isn't of the right kind"));
    let out = s.read_out();
    assert!(
        out.contains("button \"Photo\"") && out.contains("a.png"),
        "{out}"
    );
}

#[test]
fn a_file_field_holds_several_within_limits() {
    let at = some_files("several");
    let mut s = file::screen();
    let have = |s: &Screen<file::UiState>| -> Vec<String> {
        let all = ruvi::paths(&s.ui().page.many);
        all.map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
            .collect()
    };
    s.drop_files("Papers", [at("b.txt"), at("big.txt")]);
    assert_eq!(have(&s), ["b.txt"]);
    assert_eq!(s.ui().page.reasons, "max-file-size");
    assert!(
        s.shows("big.txt is bigger than 1000 B"),
        "{:?}",
        s.read_out()
    );
    assert!(s.shows("1 / 3 (600 B)"));
    // Added; one that is there, one too much for the total, and a folder.
    s.drop_files(
        "Papers",
        [
            at("a.png"),
            at("b.txt"),
            at("c.txt"),
            at("d.pdf"),
            at("e.PDF"),
            at("f.txt"),
        ],
    );
    assert_eq!(have(&s), ["b.txt", "a.png", "c.txt"].map(String::from));
    assert_eq!(
        s.ui().page.reasons,
        "duplicate\nmax-total-size\nmax-files\nunreadable"
    );
    assert!(s.shows("b.txt is there already (+3)"));
    assert!(s.shows("3 / 3 (1.3 KB)"));
    assert_eq!(s.ui().page.changed, 2);
    // The label keeps off the border, also over two lines of chips.
    for w in [800.0, 320.0] {
        s.resize(w, 800.0);
        s.settle();
        let label = s.place_of("Papers").unwrap();
        let frame = by_id(&s, "many");
        let top = frame.iter().find(|b| b.extra[0] > 0.0).unwrap().rect[1];
        assert!(label.y - top >= 5.0, "{w}: {} and {top}", label.y);
    }
    // A chip's button.
    s.reader_press("Remove a.png");
    assert_eq!(have(&s), ["b.txt", "c.txt"].map(String::from));
    assert!(s.shows("2 / 3 (1.3 KB)") && !s.shows("a.png"));
    // The app changes it: the size isn't known then.
    s.ui_mut().page.many = at("d.pdf");
    s.update();
    assert!(s.shows("d.pdf") && s.shows("1 / 3"));
    s.reader_press("Clear");
    assert_eq!((s.ui().page.many.as_str(), s.ui().page.cleared), ("", 1));
}

#[test]
fn a_file_field_shows_that_files_are_held() {
    let mut s = file::screen();
    let border = |s: &Screen<file::UiState>, id: &str| {
        let boxes = by_id(s, id);
        boxes
            .iter()
            .find(|b| b.extra[0] > 0.0)
            .map(|b| b.border_color)
    };
    let (one, line) = (border(&s, "one"), border(&s, "many"));
    assert!(one.is_some() && one == line);
    s.hold_files(true);
    s.settle();
    assert_ne!(border(&s, "one"), one);
    assert_ne!(border(&s, "many"), line);
    assert!(s.shows("Help"), "`hide-hint` shows it now");
    s.hold_files(false);
    s.settle();
    assert_eq!(border(&s, "one"), one);
    assert!(!s.shows("Help"));
    assert!(
        s.shows("Something") && s.shows("many"),
        "display-value and counter-label"
    );
}

#[test]
fn an_uploader_shows_what_the_app_says() {
    let at = some_files("uploader");
    let mut s = uploader::screen();
    let names = |s: &Screen<uploader::UiState>| -> Vec<String> {
        s.ui().page.files.iter().map(|f| f.name.clone()).collect()
    };
    assert!(s.shows("0 files") && s.shows("Bring it on") && s.shows("Mine"));
    s.choose_files([at("b.txt"), at("a.png"), at("e.PDF")]);
    s.click("Drop files here, or click to choose them");
    s.settle();
    assert_eq!(names(&s), ["b.txt", "e.PDF"]);
    assert_eq!(
        (s.ui().page.reasons.as_str(), s.ui().page.changed),
        ("accept", 1)
    );
    assert!(s.shows("a.png isn't of the right kind") && s.shows("2 files · 620 B"));
    // Those that are there count.
    s.drop_files(
        "Papers",
        [at("b.txt"), at("big.txt"), at("d.pdf"), at("c.txt")],
    );
    assert_eq!(names(&s), ["b.txt", "e.PDF", "d.pdf"]);
    assert_eq!(
        s.ui().page.reasons,
        "duplicate\nmax-file-size\nmax-total-size"
    );
    // How it goes.
    let sent = |s: &mut Screen<uploader::UiState>, n: usize, status: &str, progress: f32| {
        let f = &mut s.ui_mut().page.files[n];
        (f.status, f.progress) = (status.into(), progress);
        s.update();
    };
    sent(&mut s, 0, "uploading", 0.4);
    assert!(s.shows("600 B · uploading 40%"));
    assert!(s.read_out().contains("progress"), "{}", s.read_out());
    sent(&mut s, 0, "uploaded", 1.0);
    sent(&mut s, 1, "failed", 0.0);
    assert!(s.shows("600 B · uploaded") && s.shows("20 B · failed"));
    s.ui_mut().page.files[1].error = "No room".into();
    s.update();
    assert!(s.shows("20 B · No room"));
    // Its buttons.
    s.reader_press("Upload");
    s.ui_mut().page.busy = true;
    s.update();
    s.reader_press("Stop");
    assert_eq!((s.ui().page.started, s.ui().page.stopped), (1, 1));
    s.reader_press("Remove e.PDF");
    assert_eq!(names(&s), ["b.txt", "d.pdf"]);
    assert_eq!(s.ui().page.changed, 3);
    // One that only shows them, and one that is off.
    for label in ["Only shown", "Gray"] {
        s.drop_files(label, [at("e.PDF")]);
        assert_eq!(names(&s).len(), 2, "{label}");
    }
}
