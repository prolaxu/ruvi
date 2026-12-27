//! Cuts a TrueType font down to a few characters: of the 160 KB of the icon
//! font, an app needs the few icons it shows. Those that the app drew itself
//! are added to it.
//!
//! What is in the glyphs stays as it is; they only get new numbers. Any
//! surprise in the font gives `None`, and the whole font is used instead.

use crate::svg::Glyph;
use std::collections::BTreeMap;

fn u16_at(d: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

/// The tables of a font by name.
fn tables(font: &[u8]) -> Option<BTreeMap<[u8; 4], &[u8]>> {
    (0..usize::from(u16_at(font, 4)?))
        .map(|i| {
            let at = 12 + 16 * i;
            let from = u32_at(font, at + 8)? as usize;
            let len = u32_at(font, at + 12)? as usize;
            let name = font.get(at..at + 4)?.try_into().ok()?;
            Some((name, font.get(from..from.checked_add(len)?)?))
        })
        .collect()
}

/// The number of `c`'s glyph, from the table for Windows, which every font has.
fn glyph(cmap: &[u8], c: char) -> Option<u16> {
    let c = u16::try_from(u32::from(c)).ok()?;
    let sub = (0..usize::from(u16_at(cmap, 2)?)).find_map(|i| {
        let at = 4 + 8 * i;
        let windows = (u16_at(cmap, at)?, u16_at(cmap, at + 2)?) == (3, 1);
        windows.then(|| cmap.get(u32_at(cmap, at + 4)? as usize..))?
    })?;
    if u16_at(sub, 0)? != 4 {
        return None;
    }
    let twice = usize::from(u16_at(sub, 6)?);
    let (ends, starts) = (14, 16 + twice);
    let (deltas, ranges) = (starts + twice, starts + 2 * twice);
    let i = (0..twice)
        .step_by(2)
        .find(|i| u16_at(sub, ends + i).is_some_and(|end| end >= c))?;
    let start = u16_at(sub, starts + i)?;
    let delta = u16_at(sub, deltas + i)?;
    let range = u16_at(sub, ranges + i)?;
    let id = match (start <= c, range) {
        (false, _) => 0,
        (true, 0) => c.wrapping_add(delta),
        (true, r) => {
            let at = ranges + i + usize::from(r) + 2 * usize::from(c - start);
            match u16_at(sub, at)? {
                0 => 0,
                id => id.wrapping_add(delta),
            }
        }
    };
    (id != 0).then_some(id)
}

/// Where in a glyph the numbers of the glyphs it is put together from are.
fn parts(glyph: &[u8]) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    // Fewer than no outlines: it is made of others.
    if glyph.is_empty() || u16_at(glyph, 0)? < 0x8000 {
        return Some(out);
    }
    let mut at = 10;
    loop {
        let flags = u16_at(glyph, at)?;
        out.push(at + 2);
        at += 4;
        at += if flags & 1 != 0 { 4 } else { 2 };
        at += match flags {
            f if f & 0x8 != 0 => 2,
            f if f & 0x40 != 0 => 4,
            f if f & 0x80 != 0 => 8,
            _ => 0,
        };
        if flags & 0x20 == 0 {
            return Some(out);
        }
    }
}

/// A glyph as the table `glyf` has it: its box, where each outline ends, and
/// then the points, each as the way from the one before.
fn drawn(g: &Glyph) -> Option<Vec<u8>> {
    let small = |v: i64| i16::try_from(v).ok();
    let mut points: Vec<(i64, i64)> = Vec::new();
    let mut ends = Vec::new();
    for p in &g.outline {
        points.extend(p);
        ends.extend(u16::try_from(points.len() - 1).ok()?.to_be_bytes());
    }
    let (mut low, mut high) = (*points.first()?, *points.first()?);
    for p in &points {
        low = (low.0.min(p.0), low.1.min(p.1));
        high = (high.0.max(p.0), high.1.max(p.1));
    }
    let mut out = Vec::new();
    for v in [g.outline.len() as i64, low.0, low.1, high.0, high.1] {
        out.extend(small(v)?.to_be_bytes());
    }
    out.extend(ends);
    out.extend([0, 0]); // no instructions
    let (mut flags, mut xs, mut ys) = (Vec::new(), Vec::new(), Vec::new());
    let mut at = (0, 0);
    for p in &points {
        // On the outline, not a handle beside it.
        let mut flag = 1;
        let ways = [(p.0 - at.0, &mut xs, 2, 16), (p.1 - at.1, &mut ys, 4, 32)];
        for (by, to, short, same) in ways {
            match by {
                0 => flag |= same,
                -255..=255 => {
                    flag |= if by > 0 { short | same } else { short };
                    to.push(by.unsigned_abs() as u8);
                }
                _ => to.extend(small(by)?.to_be_bytes()),
            }
        }
        flags.push(flag);
        at = *p;
    }
    // The same flag again is a number after the first.
    for same in flags.chunk_by(|a, b| a == b) {
        for part in same.chunks(256) {
            match part {
                [one] => out.push(*one),
                [one, more @ ..] => out.extend([one | 8, more.len() as u8]),
                [] => {}
            }
        }
    }
    out.extend(xs);
    out.extend(ys);
    Some(out)
}

/// `font` with only the characters `keep` and with those in `own`, which are
/// in the order of the characters, or `None` if that can't be done.
pub(crate) fn subset(font: &[u8], keep: &[char], own: &[(char, &Glyph)]) -> Option<Vec<u8>> {
    let t = tables(font)?;
    let get = |name: &[u8; 4]| t.get(name).copied();
    let (head, hhea, hmtx) = (get(b"head")?, get(b"hhea")?, get(b"hmtx")?);
    let (loca, glyf, maxp) = (get(b"loca")?, get(b"glyf")?, get(b"maxp")?);
    let long = u16_at(head, 50)? != 0;
    let place = |i: usize| -> Option<usize> {
        Some(match long {
            true => u32_at(loca, 4 * i)? as usize,
            false => 2 * usize::from(u16_at(loca, 2 * i)?),
        })
    };
    let data = |g: u16| glyf.get(place(g.into())?..place(usize::from(g) + 1)?);

    let mut chars: Vec<char> = keep.to_vec();
    chars.sort_unstable();
    chars.dedup();
    let cmap = get(b"cmap")?;
    // Old numbers, in the order of the new ones. The first is what is shown
    // for a character the font doesn't have, and has to be there.
    let mut ids = vec![0];
    let mut mapped = Vec::new();
    for c in chars {
        let g = glyph(cmap, c)?;
        let new = ids.iter().position(|i| *i == g).unwrap_or_else(|| {
            ids.push(g);
            ids.len() - 1
        });
        mapped.push((u32::from(c) as u16, new as u16));
    }
    let mut glyphs: Vec<Vec<u8>> = Vec::new();
    while glyphs.len() < ids.len() {
        let mut d = data(ids[glyphs.len()])?.to_vec();
        for at in parts(&d)? {
            let part = u16_at(&d, at)?;
            let new = ids.iter().position(|i| *i == part).unwrap_or_else(|| {
                ids.push(part);
                ids.len() - 1
            });
            d[at..at + 2].copy_from_slice(&(new as u16).to_be_bytes());
        }
        d.resize(d.len().next_multiple_of(4), 0);
        glyphs.push(d);
    }
    for (i, (c, g)) in own.iter().enumerate() {
        let c = u16::try_from(u32::from(*c)).ok()?;
        mapped.push((c, u16::try_from(ids.len() + i).ok()?));
        let mut d = drawn(g)?;
        d.resize(d.len().next_multiple_of(4), 0);
        glyphs.push(d);
    }
    mapped.sort_unstable();

    let (mut new_glyf, mut new_loca) = (Vec::new(), vec![0; 4]);
    for g in &glyphs {
        new_glyf.extend(g);
        new_loca.extend((new_glyf.len() as u32).to_be_bytes());
    }
    // The last width is for all after it, too.
    let widths = usize::from(u16_at(hhea, 34)?).checked_sub(1)?;
    let mut new_hmtx = Vec::new();
    for g in &ids {
        let g = usize::from(*g);
        new_hmtx.extend(hmtx.get(4 * g.min(widths)..)?.get(..2)?);
        let side = match g <= widths {
            true => 4 * g + 2,
            false => 4 * (widths + 1) + 2 * (g - widths - 1),
        };
        new_hmtx.extend(hmtx.get(side..side + 2)?);
    }
    let most = |table: &mut [u8], at: usize, value: usize| -> Option<()> {
        let value = u16::try_from(value).ok()?.max(u16_at(table, at)?);
        table[at..at + 2].copy_from_slice(&value.to_be_bytes());
        Some(())
    };
    let count = (glyphs.len() as u16).to_be_bytes();
    let with = |table: &[u8], at: usize, value: [u8; 2]| -> Option<Vec<u8>> {
        let mut out = table.to_vec();
        out.get_mut(at..at + 2)?.copy_from_slice(&value);
        Some(out)
    };
    let (mut new_hhea, mut new_maxp) = (with(hhea, 34, count)?, with(maxp, 4, count)?);
    for (_, g) in own {
        new_hmtx.extend(g.width.to_be_bytes());
        // Where it begins, which is where its box does.
        let left = g.outline.iter().flatten().map(|p| p.0).min()?;
        new_hmtx.extend(i16::try_from(left).ok()?.to_be_bytes());
        most(&mut new_hhea, 10, g.width.into())?;
        most(&mut new_maxp, 6, g.outline.iter().map(Vec::len).sum())?;
        most(&mut new_maxp, 8, g.outline.len())?;
    }
    let mut new_head = with(head, 50, [0, 1])?;
    // The sum over the whole font, which nobody checks.
    new_head.get_mut(8..12)?.fill(0);

    let mut out: Vec<([u8; 4], Vec<u8>)> = vec![
        (*b"cmap", new_cmap(&mapped)),
        (*b"glyf", new_glyf),
        (*b"head", new_head),
        (*b"hhea", new_hhea),
        (*b"hmtx", new_hmtx),
        (*b"loca", new_loca),
        (*b"maxp", new_maxp),
    ];
    // The family's name, by which text finds the font.
    for name in [b"OS/2", b"name"] {
        out.push((*name, get(name)?.to_vec()));
    }
    out.sort();
    Some(file(&out))
}

/// One segment for each character, all of them found by adding to its number.
fn new_cmap(chars: &[(u16, u16)]) -> Vec<u8> {
    let mut all: Vec<(u16, u16)> = chars.iter().filter(|c| c.0 != 0xffff).copied().collect();
    all.push((0xffff, 0));
    let n = all.len() as u16;
    let log = 15 - n.leading_zeros() as u16;
    let search = 2u16 << log;
    let mut sub = Vec::new();
    let header = [4, 16 + 8 * n, 0, 2 * n, search, log, 2 * n - search];
    sub.extend(header.map(u16::to_be_bytes).concat());
    sub.extend(all.iter().flat_map(|c| c.0.to_be_bytes()));
    sub.extend([0, 0]);
    sub.extend(all.iter().flat_map(|c| c.0.to_be_bytes()));
    sub.extend(all.iter().flat_map(|c| c.1.wrapping_sub(c.0).to_be_bytes()));
    sub.extend(std::iter::repeat_n(0, 2 * all.len()));
    let mut out = [0u16, 1, 3, 1, 0, 12].map(u16::to_be_bytes).concat();
    out.extend(sub);
    out
}

fn file(tables: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let n = tables.len() as u16;
    let log = 15 - n.leading_zeros() as u16;
    let search = 16u16 << log;
    let mut out = vec![0, 1, 0, 0];
    out.extend(
        [n, search, log, 16 * n - search]
            .map(u16::to_be_bytes)
            .concat(),
    );
    let mut at = 12 + 16 * tables.len();
    for (name, d) in tables {
        let sum = d.chunks(4).fold(0u32, |sum, c| {
            let mut word = [0; 4];
            word[..c.len()].copy_from_slice(c);
            sum.wrapping_add(u32::from_be_bytes(word))
        });
        out.extend(name);
        out.extend(
            [sum, at as u32, d.len() as u32]
                .map(u32::to_be_bytes)
                .concat(),
        );
        at += d.len().next_multiple_of(4);
    }
    for (_, d) in tables {
        out.extend(d);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ICONS as FONT;

    /// A glyph's outline with the parts it is made of, and its width.
    fn look(font: &[u8], c: char) -> (Vec<Vec<u8>>, [u8; 2]) {
        let t = tables(font).expect("a font");
        let long = u16_at(t[b"head"], 50) != Some(0);
        let place = |i: usize| match long {
            true => u32_at(t[b"loca"], 4 * i).unwrap() as usize,
            false => 2 * usize::from(u16_at(t[b"loca"], 2 * i).unwrap()),
        };
        let first = usize::from(glyph(t[b"cmap"], c).expect("in the font"));
        let last = usize::from(u16_at(t[b"hhea"], 34).unwrap()) - 1;
        let width = t[b"hmtx"][4 * first.min(last)..][..2].try_into().unwrap();
        let (mut out, mut todo) = (Vec::new(), vec![first]);
        while let Some(g) = todo.pop() {
            let mut d = t[b"glyf"][place(g)..place(g + 1)].to_vec();
            for at in parts(&d).unwrap() {
                todo.push(u16_at(&d, at).unwrap().into());
                d[at..at + 2].fill(0);
            }
            d.resize(d.len().next_multiple_of(4), 0);
            out.push(d);
        }
        (out, width)
    }

    #[test]
    fn icons_look_the_same_in_the_small_font() {
        let all: Vec<char> = crate::icons::ICONS.iter().map(|i| i.1).collect();
        for keep in [&all[..], &all[..1], &all[5..60]] {
            let small = subset(FONT, keep, &[]).expect("a font");
            for c in keep {
                assert_eq!(look(FONT, *c), look(&small, *c), "{c:?}");
            }
        }
    }

    #[test]
    fn a_few_icons_are_a_small_font() {
        let keep = ["close", "check", "search", "settings"].map(|n| crate::icons::get(n).unwrap());
        let small = subset(FONT, &keep, &[]).expect("a font");
        assert!(small.len() < 6000, "{} bytes", small.len());
        let t = tables(&small).unwrap();
        assert_eq!(glyph(t[b"cmap"], crate::icons::get("home").unwrap()), None);
        assert!(subset(FONT, &[], &[]).is_some());
    }

    /// Reads a glyph's points back, as a program that draws it does.
    fn points(mut d: &[u8]) -> Vec<Vec<(i64, i64)>> {
        let mut take = |n: usize| {
            let (a, b) = d.split_at(n);
            d = b;
            a
        };
        let word = |b: &[u8]| i64::from(i16::from_be_bytes([b[0], b[1]]));
        let outlines = word(take(2)) as usize;
        take(8);
        let ends: Vec<usize> = (0..outlines).map(|_| word(take(2)) as usize + 1).collect();
        assert_eq!(word(take(2)), 0, "instructions");
        let count = *ends.last().unwrap();
        let mut flags = Vec::new();
        while flags.len() < count {
            let f = take(1)[0];
            let times = if f & 8 != 0 { take(1)[0] } else { 0 };
            flags.extend(vec![f; usize::from(times) + 1]);
        }
        assert_eq!(flags.len(), count);
        let mut along = |short: u8, same: u8| -> Vec<i64> {
            let mut at = 0;
            let mut next = |f: &u8| {
                at += match (f & short != 0, f & same != 0) {
                    (true, true) => i64::from(take(1)[0]),
                    (true, false) => -i64::from(take(1)[0]),
                    (false, true) => 0,
                    (false, false) => word(take(2)),
                };
                at
            };
            flags.iter().map(&mut next).collect()
        };
        let (xs, ys) = (along(2, 16), along(4, 32));
        let all: Vec<_> = xs.into_iter().zip(ys).collect();
        let mut from = 0;
        let mut part = |end: &usize| all[std::mem::replace(&mut from, *end)..*end].to_vec();
        ends.iter().map(&mut part).collect()
    }

    #[test]
    fn icons_of_the_app_are_added() {
        let far = Glyph {
            width: 3000,
            outline: vec![
                vec![(-300, -256), (-300, 1536), (2999, 1536), (2999, -256)],
                vec![(0, 0), (255, 0), (511, 300), (511, 301), (256, 45)],
            ],
        };
        // More points of one kind than a number has room for.
        let step = |i: i64| (10 + i, 20 + i);
        let long = Glyph {
            width: 1792,
            outline: vec![(0..600).map(step).collect()],
        };
        let search = crate::icons::get("search").unwrap();
        let own = [('\u{e000}', &far), ('\u{e001}', &long)];
        for keep in [&[search][..], &[]] {
            let font = subset(FONT, keep, &own).expect("a font");
            for (c, g) in own {
                let (d, width) = look(&font, c);
                assert_eq!(width, g.width.to_be_bytes());
                assert_eq!(points(&d[0]), g.outline);
            }
            for c in keep {
                assert_eq!(look(FONT, *c), look(&font, *c));
            }
        }
    }

    #[test]
    fn drawings_have_the_size_of_the_fonts_letters() {
        let t = tables(FONT).unwrap();
        let em = u16_at(t[b"head"], 18).unwrap();
        assert_eq!(f64::from(em), crate::svg::EM);
        let (up, down) = (u16_at(t[b"hhea"], 4), u16_at(t[b"hhea"], 6));
        let (up, down) = (up.unwrap() as i16, down.unwrap() as i16);
        assert_eq!((up, down), (1536, -256));
    }

    #[test]
    fn only_the_icons_shown_are_kept() {
        let ui = |body: &str| {
            let page = format!("<template title=\"T\"><row>{body}</row></template>");
            crate::parse::parse(&page, "t.rui").expect("a page").icons
        };
        let all = ["check", "close", "search"].map(|n| crate::icons::get(n).unwrap());
        let mut shown =
            ui("<icon name=\"search\"/><icon :name=\"is_dark() ? 'check' : 'close'\"/>");
        for c in all {
            assert!(shown.contains(&c), "{c:?} of {shown:?}");
        }
        shown.dedup();
        assert_eq!(shown.len(), 3);
        assert!(ui("<text>no icon</text>").is_empty());
    }

    #[test]
    fn both_crates_have_the_same_font() {
        let other = concat!(env!("CARGO_MANIFEST_DIR"), "/../ruvi/assets/icons.ttf");
        assert!(std::fs::read(other).expect("the font") == FONT);
    }

    #[test]
    fn a_broken_font_is_refused() {
        assert_eq!(subset(&[], &['a'], &[]), None);
        assert_eq!(subset(FONT, &['a'], &[]), None, "it has no letters");
        // Cut off anywhere, it may be refused, but doesn't panic.
        let search = crate::icons::get("search").unwrap();
        for len in (0..FONT.len()).step_by(997) {
            let _ = subset(&FONT[..len], &[search], &[]);
        }
    }
}
