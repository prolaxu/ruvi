//! Input at random that is rougher than [`Screen::monkey`]'s. A page that has
//! lists hands over how an app would change them in the middle of it.

use ruvi::testing::Screen;
use ruvi::View;

/// Runs a few seeds on the page that `make` makes; odd ones with animations.
/// `RUVI_STRESS=500 cargo test -p ruvi-tests stress` runs that many.
pub fn stress<V: View>(make: impl Fn() -> Screen<V>, change: impl Fn(&mut V, usize) + Copy) {
    let seeds = std::env::var("RUVI_STRESS").ok();
    let seeds = seeds.and_then(|n| n.parse().ok()).unwrap_or(4);
    for seed in 0..seeds {
        make().stress(seed, 300, change);
    }
}

/// Something an app does to a list: `n` says what.
pub fn shuffle<T>(list: &mut Vec<T>, n: usize, make: impl Fn(usize) -> T) {
    let at = n / 8 % list.len().max(1);
    match n % 8 {
        0 => list.clear(),
        1 => list.truncate(at),
        2 if !list.is_empty() => drop(list.remove(at)),
        3 if !list.is_empty() => list.rotate_left(at),
        4 => list.insert(0, make(n)),
        5 => list.extend((0..at + 40).map(make)),
        _ => list.push(make(n)),
    }
}
