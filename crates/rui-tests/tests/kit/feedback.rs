use super::*;

page!(banner, "banner");
page!(linear_progress, "linear-progress");
page!(skeleton, "skeleton");
page!(spinner, "spinner");
page!(circular_progress, "circular-progress");

#[test]
fn banner() {
    let mut s = banner::screen();
    assert!(s.shows("Saved"));
    let tint = around(&s, "Saved").bg_color_start;
    assert_eq!(tint[..3], banner::colors::POSITIVE[..3]);
    assert!(label(&s, "Undo").x > 800.0, "the action is at the end");
    s.click("Undo");
    assert_eq!(s.ui().page.undone, 1, "the action slot");
    let (saved, slow) = (around(&s, "Saved"), around(&s, "Slow"));
    assert!(slow.rect[3] < saved.rect[3], "dense");
    let icon = s.ui().texts().iter().find(|t| t.weight == 0);
    assert_eq!(icon.map(|t| t.color), Some(banner::colors::WARNING));
}

#[test]
fn linear_progress() {
    let mut s = linear_progress::screen();
    for (done, width) in [(0.25, 50.0), (1.0, 200.0), (7.0, 200.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let [track, bar, ..] = by_id(&s, "bar") else {
            panic!("a track and a bar")
        };
        assert_eq!((track.rect[2], track.rect[3]), (200.0, 8.0));
        assert!(near(bar.rect[2], width), "{done}: {}", bar.rect[2]);
        assert!(track.style[0] > 0.0, "rounded");
    }
    let [track, bar, ..] = by_id(&s, "red") else {
        panic!("a track and a bar")
    };
    assert_eq!(track.bg_color_start, linear_progress::colors::POSITIVE);
    assert_eq!(bar.bg_color_start, linear_progress::colors::NEGATIVE);
    assert_eq!((track.style[0], bar.style[0]), (0.0, 0.0), "square ends");
}

#[test]
fn skeleton() {
    let s = skeleton::screen();
    let size = |id: &str| (by_id(&s, id)[0].rect[2], by_id(&s, id)[0].rect[3]);
    assert_eq!(size("line"), (120.0, 14.0));
    assert_eq!(size("rect").1, 96.0);
    assert_eq!(size("circle"), (40.0, 40.0));
    let index = |id: &str| s.ui().meta().box_ids.iter().position(|b| *b == Some(id));
    let fades = |id: &str| {
        s.ui()
            .meta()
            .effects
            .iter()
            .any(|e| Some(e.index) == index(id))
    };
    assert!(fades("line") && !fades("still"));
}

#[test]
fn spinner() {
    let s = spinner::screen();
    let (plain, big) = (by_id(&s, "plain")[0], by_id(&s, "big")[0]);
    assert_eq!(
        (plain.rect[2], plain.rect[3], plain.extra[0]),
        (24.0, 24.0, 3.0)
    );
    assert_eq!((big.rect[2], big.rect[3], big.extra[0]), (40.0, 40.0, 5.0));
    assert_eq!(big.border_color, spinner::colors::NEGATIVE);
    assert!(plain.extra[3] > 0.0 && s.ui().meta().effects.len() == 2);
}

#[test]
fn circular_progress() {
    let mut s = circular_progress::screen();
    for (done, arc) in [(0.25, 0.25), (1.0, 1.0), (7.0, 1.0)] {
        s.ui_mut().page.done = done;
        s.update();
        let [track, ring, ..] = by_id(&s, "job") else {
            panic!("a track and a ring")
        };
        assert_eq!((track.rect, track.rect[2]), (ring.rect, 60.0));
        assert_eq!((ring.extra[0], ring.extra[3]), (6.0, arc));
        assert_eq!(track.border_color, circular_progress::colors::SURFACE);
        assert_eq!(ring.border_color, circular_progress::colors::POSITIVE);
    }
    s.ui_mut().page.done = 0.5;
    s.update();
    assert!(s.shows("50"), "what it holds");
    assert_eq!(s.ui().meta().effects.len(), 1, "only the busy one turns");
}
