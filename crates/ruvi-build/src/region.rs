//! The outline of what several shapes cover together, with holes where none
//! does: the lines of an icon cross and touch, and a font's glyph has to be
//! one clean outline.
//!
//! Everything is on the grid of the font's units, so all decisions are exact.
//! Curves are lines by then, shorter than anyone can see.

/// A point in font units, y up.
pub(crate) type Point = (i64, i64);

/// More lines than an icon needs, also after they are cut where they meet. Each
/// is compared with the others, so a whole map would take minutes.
const MOST: usize = 10_000;
/// How often lines may meet: more often than there are places where they do, as
/// all lines of a dot can go through its middle.
const MEET: usize = 1_000_000;

/// Shapes that are filled together.
#[derive(Default)]
pub(crate) struct Layer {
    /// What lies in two of them is out again, as with `fill-rule="evenodd"`.
    pub evenodd: bool,
    pub shapes: Vec<Vec<Point>>,
}

/// A piece of an outline from `a` to `b`, which is right of it, or above.
struct Edge {
    a: Point,
    b: Point,
    /// How often each layer goes along it, less how often it comes back.
    times: Vec<(usize, i32)>,
}

fn cross(o: Point, a: Point, b: Point) -> i64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Twice the area in `shape`, negative if it goes clockwise.
pub(crate) fn area(shape: &[Point]) -> i64 {
    let next = shape.iter().cycle().skip(1);
    let all = shape.iter().zip(next);
    all.map(|(a, b)| a.0 * b.1 - a.1 * b.0).sum()
}

/// The outlines around all points that are in a layer and, if there is one,
/// in the rectangle `within`: clockwise, and holes the other way.
///
/// `None` if they are of more than [`MOST`] lines.
pub(crate) fn outline(layers: &[Layer], within: Option<(Point, Point)>) -> Option<Vec<Vec<Point>>> {
    let rings = cover(layers, within)?.into_iter().map(|r| straight(&r));
    // Without specks from the corners that were moved onto the grid.
    let rings = rings.filter(|r| r.len() > 2 && area(r).abs() > 16);
    Some(rings.collect())
}

/// [`outline`] with all points that are on it.
fn cover(layers: &[Layer], within: Option<(Point, Point)>) -> Option<Vec<Vec<Point>>> {
    let mut lines = Vec::new();
    let mut add = |shape: &[Point], layer: usize| {
        let next = shape.iter().cycle().skip(1);
        for (&a, &b) in shape.iter().zip(next) {
            match a.cmp(&b) {
                std::cmp::Ordering::Less => lines.push((a, b, layer, 1)),
                std::cmp::Ordering::Greater => lines.push((b, a, layer, -1)),
                std::cmp::Ordering::Equal => {}
            }
        }
    };
    for (i, layer) in layers.iter().enumerate() {
        layer.shapes.iter().for_each(|s| add(s, i));
    }
    if let Some((a, b)) = within {
        add(&[a, (b.0, a.1), b, (a.0, b.1)], layers.len());
    }
    let edges = split(&merge(lines))?;

    let inside = |winding: &[i32]| {
        let filled = |(l, w): (&Layer, &i32)| match l.evenodd {
            true => w % 2 != 0,
            false => *w != 0,
        };
        layers.iter().zip(winding).any(filled) && (within.is_none() || winding[layers.len()] != 0)
    };
    let mut kept = Vec::new();
    let mut winding = vec![0; layers.len() + 1];
    for (i, e) in edges.iter().enumerate() {
        winding.fill(0);
        beside(&edges, i, &mut winding);
        let far = inside(&winding);
        for (layer, n) in &e.times {
            winding[*layer] += n;
        }
        let near = inside(&winding);
        if far != near {
            // What is filled is on the right of the way it goes.
            let along = match e.a.0 == e.b.0 {
                true => far,
                false => near,
            };
            kept.push(if along { (e.a, e.b) } else { (e.b, e.a) });
        }
    }
    Some(rings(kept))
}

type Line = (Point, Point, usize, i32);

/// Each edge once, without those that a layer goes along and back.
fn merge(mut lines: Vec<Line>) -> Vec<Edge> {
    lines.sort_unstable();
    let mut out: Vec<Edge> = Vec::new();
    for (a, b, layer, n) in lines {
        if out.last().is_none_or(|e| (e.a, e.b) != (a, b)) {
            let times = Vec::new();
            out.push(Edge { a, b, times });
        }
        let Some(edge) = out.last_mut() else { continue };
        match edge.times.last_mut() {
            Some((l, times)) if *l == layer => *times += n,
            _ => edge.times.push((layer, n)),
        }
    }
    for e in &mut out {
        e.times.retain(|(_, n)| *n != 0);
    }
    out.retain(|e| !e.times.is_empty());
    out
}

/// Splits edges where they meet, so that none crosses another. A place that is
/// between the points of the grid moves to the nearest one, and so does every
/// edge that comes as near to it.
fn split(edges: &[Edge]) -> Option<Vec<Edge>> {
    if edges.len() > MOST {
        return None;
    }
    let mut met = 0;
    let mut on: Vec<Vec<Point>> = edges.iter().map(|e| vec![e.a, e.b]).collect();
    let mut points: Vec<Point> = on.iter().flatten().copied().collect();
    for (i, e) in edges.iter().enumerate() {
        // They are in the order of their left ends.
        for (j, f) in edges.iter().enumerate().skip(i + 1) {
            if f.a.0 > e.b.0 {
                break;
            }
            if let Some(p) = meeting(e, f) {
                met += 1;
                if met > MEET {
                    return None;
                }
                on[i].push(p);
                on[j].push(p);
                points.push(p);
            }
        }
    }
    points.sort_unstable();
    points.dedup();
    if points.len() > MOST {
        return None;
    }
    let mut lines = Vec::new();
    for (e, mut on) in edges.iter().zip(on) {
        let (low, high) = (e.a.1.min(e.b.1), e.a.1.max(e.b.1));
        let (dx, dy) = (e.b.0 - e.a.0, e.b.1 - e.a.1);
        let from = points.partition_point(|p| p.0 < e.a.0);
        for p in points[from..].iter().take_while(|p| p.0 <= e.b.0) {
            let near = || 2 * cross(e.a, e.b, *p).abs() < dx.abs() + dy.abs();
            if (low..=high).contains(&p.1) && near() {
                on.push(*p);
            }
        }
        on.sort_unstable_by_key(|p| (dx * (p.0 - e.a.0) + dy * (p.1 - e.a.1), *p));
        on.dedup();
        for pair in on.windows(2) {
            for (layer, n) in &e.times {
                lines.push(match pair[0] < pair[1] {
                    true => (pair[0], pair[1], *layer, *n),
                    false => (pair[1], pair[0], *layer, -n),
                });
            }
        }
    }
    Some(merge(lines)).filter(|all| all.len() <= MOST)
}

/// The point of the grid nearest to where two edges cross.
fn meeting(e: &Edge, f: &Edge) -> Option<Point> {
    let (low, high) = (e.a.1.min(e.b.1), e.a.1.max(e.b.1));
    if f.a.1.max(f.b.1) < low || f.a.1.min(f.b.1) > high {
        return None;
    }
    let r = (e.b.0 - e.a.0, e.b.1 - e.a.1);
    let s = (f.b.0 - f.a.0, f.b.1 - f.a.1);
    let between = (f.a.0 - e.a.0, f.a.1 - e.a.1);
    let times = |a: Point, b: Point| i128::from(a.0 * b.1 - a.1 * b.0);
    let whole = times(r, s);
    let (t, u) = (times(between, s), times(between, r));
    let sign = whole.signum();
    let (whole, t, u) = (whole * sign, t * sign, u * sign);
    if whole == 0 || t < 0 || t > whole || u < 0 || u > whole {
        return None; // side by side, or apart
    }
    let at = |from: i64, by: i64| {
        let by = (2 * i128::from(by) * t + whole).div_euclid(2 * whole);
        from + by as i64
    };
    Some((at(e.a.0, r.0), at(e.a.1, r.1)))
}

/// Adds up how often each layer goes around the points just above the middle
/// of edge `i`, or just right of it if it is upright.
fn beside(edges: &[Edge], i: usize, winding: &mut [i32]) {
    let e = &edges[i];
    let upright = e.a.0 == e.b.0;
    // Twice as fine a grid, for the middle to be on it.
    let m = (e.a.0 + e.b.0, e.a.1 + e.b.1);
    for (j, f) in edges.iter().enumerate() {
        if 2 * f.a.0 > m.0 && !upright {
            break; // so are those after it
        }
        if i == j {
            continue;
        }
        let (a, b) = ((2 * f.a.0, 2 * f.a.1), (2 * f.b.0, 2 * f.b.1));
        let sign = if upright {
            let rises = b.1 > a.1;
            let (low, high) = if rises { (a, b) } else { (b, a) };
            if m.1 < low.1 || m.1 >= high.1 || cross(low, high, m) <= 0 {
                continue;
            }
            if rises {
                1
            } else {
                -1
            }
        } else {
            if m.0 >= b.0 || cross(a, b, m) >= 0 {
                continue;
            }
            1
        };
        for (layer, n) in &f.times {
            winding[*layer] += n * sign;
        }
    }
}

/// Joins edges end to end.
fn rings(mut edges: Vec<(Point, Point)>) -> Vec<Vec<Point>> {
    edges.sort_unstable();
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for first in 0..edges.len() {
        let (start, mut at) = edges[first];
        if std::mem::replace(&mut used[first], true) {
            continue;
        }
        let mut ring = vec![start];
        while at != start {
            ring.push(at);
            let from = edges.partition_point(|e| e.0 < at);
            let mut next = (from..edges.len()).take_while(|i| edges[*i].0 == at);
            let Some(next) = next.find(|i| !used[*i]) else {
                break;
            };
            used[next] = true;
            at = edges[next].1;
        }
        out.push(ring);
    }
    out
}

/// `ring` without the points that are on the way between others, or less than
/// half a unit beside it.
fn straight(ring: &[Point]) -> Vec<Point> {
    let near = |a: Point, b: Point, p: &Point| {
        let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let along = (p.0 - a.0) as f64 * dx + (p.1 - a.1) as f64 * dy;
        let long = dx * dx + dy * dy;
        let off = cross(a, b, *p) as f64;
        off * off <= 0.25 * long && (0.0..=long).contains(&along)
    };
    // From a corner, which stays.
    let Some(first) = (0..ring.len()).min_by_key(|i| ring[*i]) else {
        return Vec::new();
    };
    let ring: Vec<Point> = [&ring[first..], &ring[..=first]].concat();
    let mut out = vec![ring[0]];
    let mut from = 0;
    while from + 1 < ring.len() {
        let mut to = from + 1;
        while to + 1 < ring.len()
            && ring[from + 1..=to]
                .iter()
                .all(|p| near(ring[from], ring[to + 1], p))
        {
            to += 1;
        }
        out.push(ring[to]);
        from = to;
    }
    out.pop();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(layers: &[Layer], within: Option<(Point, Point)>) -> Vec<Vec<Point>> {
        super::outline(layers, within).expect("few lines")
    }

    fn rect(x: i64, y: i64, w: i64, h: i64) -> Vec<Point> {
        vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    }

    fn layer(evenodd: bool, shapes: Vec<Vec<Point>>) -> Layer {
        Layer { evenodd, shapes }
    }

    /// How often `shapes` go around a point, which is on none of them.
    fn around(shapes: &[Vec<Point>], (x, y): (f64, f64)) -> i32 {
        let mut n = 0;
        for s in shapes {
            for (a, b) in s.iter().zip(s.iter().cycle().skip(1)) {
                let (a, b) = ((a.0 as f64, a.1 as f64), (b.0 as f64, b.1 as f64));
                if (a.1 <= y) != (b.1 <= y) {
                    let at = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
                    if at > x {
                        n += if b.1 > a.1 { 1 } else { -1 };
                    }
                }
            }
        }
        n
    }

    #[test]
    fn shapes_that_overlap_are_one() {
        let both = [layer(
            false,
            vec![rect(0, 0, 100, 100), rect(50, 50, 100, 100)],
        )];
        let out = outline(&both, None);
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].len(), area(&out[0])), (8, -2 * 17_500));
        // Turned around, or each a layer of its own: the same.
        let mut back = rect(50, 50, 100, 100);
        back.reverse();
        let apart = [
            layer(false, vec![rect(0, 0, 100, 100)]),
            layer(true, vec![back]),
        ];
        assert_eq!(outline(&apart, None), out);
    }

    #[test]
    fn holes_go_the_other_way() {
        let two = || vec![rect(0, 0, 100, 100), rect(20, 20, 60, 60)];
        let out = outline(&[layer(true, two())], None);
        let mut areas: Vec<i64> = out.iter().map(|r| area(r)).collect();
        areas.sort_unstable();
        assert_eq!(areas, [-20_000, 7_200]);
        assert_eq!(outline(&[layer(false, two())], None).len(), 1);
        // Something of another layer in the hole.
        let more = [layer(true, two()), layer(false, vec![rect(20, 20, 60, 60)])];
        assert_eq!(
            outline(&more, None),
            [vec![(0, 0), (0, 100), (100, 100), (100, 0)]]
        );
    }

    #[test]
    fn what_sticks_out_is_cut_off() {
        let out = outline(
            &[layer(false, vec![rect(-50, 20, 500, 10)])],
            Some(((0, 0), (100, 100))),
        );
        assert_eq!(out, [vec![(0, 20), (0, 30), (100, 30), (100, 20)]]);
        assert!(outline(&[], None).is_empty());
    }

    #[test]
    fn any_shapes_cover_what_they_should() {
        let mut seed = 7u64;
        let mut random = |below: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 33) % below) as i64
        };
        for round in 0..150 {
            // A small grid, so that many points and lines are on each other.
            let size = [12, 60, 1000][round % 3];
            let mut shape = || -> Vec<Point> {
                let n = 3 + random(7);
                (0..n).map(|_| (random(size), random(size))).collect()
            };
            let layers = [
                layer(false, vec![shape(), shape()]),
                layer(true, vec![shape(), shape()]),
            ];
            let out = cover(&layers, None).expect("few lines");
            let (mut wrong, mut all) = (0, 0);
            for i in 0..40 {
                for j in 0..40 {
                    let step = size as f64 / 40.0;
                    let p = (i as f64 * step + 0.137, j as f64 * step + 0.119);
                    let wanted =
                        around(&layers[0].shapes, p) != 0 || around(&layers[1].shapes, p) % 2 != 0;
                    let is = around(&out, p);
                    assert!((-1..=1).contains(&is), "{round}: {is} times around {p:?}");
                    wrong += usize::from(wanted != (is != 0));
                    all += 1;
                }
            }
            // Lines move by up to a unit onto the grid.
            let most = if size == 1000 { all / 200 } else { all / 4 };
            assert!(
                wrong <= most,
                "{round}: {wrong} of {all} of a grid of {size}"
            );
        }
    }
}
