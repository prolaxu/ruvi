use super::*;

page!(banner, "banner");
page!(linear_progress, "linear-progress");
page!(skeleton, "skeleton");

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
}
