//! Cuts a TrueType font down to a few characters: of the 160 KB of the icon
//! font, an app needs the few icons it shows.
//!
//! What is in the glyphs stays as it is; they only get new numbers. Any
//! surprise in the font gives `None`, and the whole font is used instead.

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

/// `font` with only the characters `keep`, or `None` if that can't be done.
pub(crate) fn subset(font: &[u8], keep: &[char]) -> Option<Vec<u8>> {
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
    let count = (ids.len() as u16).to_be_bytes();
    let with = |table: &[u8], at: usize, value: [u8; 2]| -> Option<Vec<u8>> {
        let mut out = table.to_vec();
        out.get_mut(at..at + 2)?.copy_from_slice(&value);
        Some(out)
    };
    let mut new_head = with(head, 50, [0, 1])?;
    // The sum over the whole font, which nobody checks.
    new_head.get_mut(8..12)?.fill(0);

    let mut out: Vec<([u8; 4], Vec<u8>)> = vec![
        (*b"cmap", new_cmap(&mapped)),
        (*b"glyf", new_glyf),
        (*b"head", new_head),
        (*b"hhea", with(hhea, 34, count)?),
        (*b"hmtx", new_hmtx),
        (*b"loca", new_loca),
        (*b"maxp", with(maxp, 4, count)?),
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
            let small = subset(FONT, keep).expect("a font");
            for c in keep {
                assert_eq!(look(FONT, *c), look(&small, *c), "{c:?}");
            }
        }
    }

    #[test]
    fn a_few_icons_are_a_small_font() {
        let keep = ["close", "check", "search", "settings"].map(|n| crate::icons::get(n).unwrap());
        let small = subset(FONT, &keep).expect("a font");
        assert!(small.len() < 6000, "{} bytes", small.len());
        let t = tables(&small).unwrap();
        assert_eq!(glyph(t[b"cmap"], crate::icons::get("home").unwrap()), None);
        assert!(subset(FONT, &[]).is_some());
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
        assert_eq!(subset(&[], &['a']), None);
        assert_eq!(subset(FONT, &['a']), None, "it has no letters");
        // Cut off anywhere, it may be refused, but doesn't panic.
        let search = crate::icons::get("search").unwrap();
        for len in (0..FONT.len()).step_by(997) {
            let _ = subset(&FONT[..len], &[search]);
        }
    }
}
