//! How tall the rows of a `virtual` list are when they differ: known for
//! those that have been laid out, guessed for the others.

/// The heights of a virtual list's rows, each with the gap after it.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    /// Each row's; negative while it isn't known.
    each: Vec<f32>,
    /// Sums over the known ones and how many there are, as a Fenwick tree.
    sums: Vec<(f64, u32)>,
    all: (f64, u32),
    /// The width they were laid out in: in another they are others.
    width: f32,
}

/// What a row is taken to be before any has been laid out.
const GUESS: f64 = 40.0;

impl Rows {
    /// Makes room for `len` rows in a list of this width.
    pub(crate) fn fit(&mut self, len: usize, width: f32) {
        if self.width != width {
            self.width = width;
            self.each.fill(-1.0);
        } else if self.each.len() == len {
            return;
        }
        self.each.resize(len, -1.0);
        self.all = (0.0, 0);
        self.sums.clear();
        self.sums.resize(len + 1, (0.0, 0));
        for i in 1..=len {
            let h = self.each[i - 1];
            if h >= 0.0 {
                self.all = (self.all.0 + f64::from(h), self.all.1 + 1);
                self.sums[i].0 += f64::from(h);
                self.sums[i].1 += 1;
            }
            let up = i + (i & i.wrapping_neg());
            if up <= len {
                let own = self.sums[i];
                self.sums[up].0 += own.0;
                self.sums[up].1 += own.1;
            }
        }
    }

    /// Row `i` turned out to be this tall.
    pub(crate) fn set(&mut self, i: usize, h: f32) {
        // Sums would never get rid of one that is no number.
        let h = if h.is_finite() { h.max(0.0) } else { 0.0 };
        let was = std::mem::replace(&mut self.each[i], h);
        if was == h {
            return;
        }
        let by = f64::from(h) - f64::from(was.max(0.0));
        let new = u32::from(was < 0.0);
        self.all = (self.all.0 + by, self.all.1 + new);
        let mut k = i + 1;
        while k < self.sums.len() {
            self.sums[k].0 += by;
            self.sums[k].1 += new;
            k += k & k.wrapping_neg();
        }
    }

    /// An unknown row: like the known ones on the whole.
    fn guess(&self) -> f64 {
        match self.all {
            (_, 0) => GUESS,
            (sum, n) => sum / f64::from(n),
        }
    }

    /// Where row `i` starts, from the top of the list. For the number of rows,
    /// where the list ends.
    pub fn top(&self, i: usize) -> f32 {
        let i = i.min(self.each.len());
        let (mut sum, mut known, mut k) = (0.0, 0, i);
        while k > 0 {
            sum += self.sums[k].0;
            known += self.sums[k].1;
            k -= k & k.wrapping_neg();
        }
        (sum + (i as f64 - f64::from(known)) * self.guess()) as f32
    }

    /// The row at `y` from the top of the list: the first or last one when
    /// that is outside it.
    pub fn at(&self, y: f32) -> usize {
        let (mut low, mut high) = (0, self.each.len());
        while low + 1 < high {
            let mid = (low + high) / 2;
            match self.top(mid) <= y {
                true => low = mid,
                false => high = mid,
            }
        }
        low
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_and_guessed() {
        let mut r = Rows::default();
        r.fit(10, 100.0);
        assert_eq!((r.top(3), r.top(10)), (120.0, 400.0));
        r.set(0, 10.0);
        r.set(4, 30.0);
        // The others are taken to be 20.
        assert_eq!((r.top(1), r.top(4), r.top(5)), (10.0, 70.0, 100.0));
        assert_eq!(r.top(10), 200.0);
        r.set(4, 50.0);
        assert_eq!((r.top(5), r.top(6)), (150.0, 180.0));
    }

    #[test]
    fn finds_the_row_at_a_place() {
        let mut r = Rows::default();
        r.fit(1000, 100.0);
        for i in 0..1000 {
            r.set(i, 10.0 + (i % 7) as f32);
        }
        let mut top = 0.0;
        for i in 0..1000 {
            assert_eq!(r.top(i), top);
            assert_eq!((r.at(top), r.at(top + 9.0)), (i, i));
            top += 10.0 + (i % 7) as f32;
        }
        assert_eq!((r.at(-5.0), r.at(1e9)), (0, 999));
        assert_eq!(Rows::default().at(3.0), 0);
    }

    #[test]
    fn keeps_what_is_known_when_rows_come_and_go() {
        let mut r = Rows::default();
        r.fit(3, 100.0);
        r.set(1, 7.0);
        r.fit(5, 100.0);
        assert_eq!(r.top(2) - r.top(1), 7.0);
        r.fit(1, 100.0);
        assert_eq!(r.top(1), 40.0);
        r.set(0, 9.0);
        r.fit(1, 50.0);
        assert_eq!(r.top(1), 40.0, "another width");
    }

    #[test]
    fn a_height_that_is_no_number_spoils_nothing() {
        let mut r = Rows::default();
        r.fit(3, 100.0);
        r.set(0, 10.0);
        r.set(1, f32::NAN);
        r.set(2, -5.0);
        assert!(r.top(3).is_finite() && r.top(3) >= 10.0, "{}", r.top(3));
        r.set(1, 20.0);
        r.set(2, 30.0);
        assert_eq!(r.top(3), 60.0);
    }
}
