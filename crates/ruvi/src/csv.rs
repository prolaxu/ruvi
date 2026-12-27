//! Tables as text, for spreadsheets.

/// A table as text, which any spreadsheet opens:
///
/// ```
/// let mut table = ruvi::Csv::new();
/// table.row(["Name", "Price"]);
/// table.row(["Tea, green", "-2.50"]);
/// table.row(["=1+1", "3"]);
/// assert_eq!(table.text(), "Name,Price\r\n\"Tea, green\",-2.50\r\n'=1+1,3\r\n");
/// ```
///
/// What has a comma, a quote or a line break in it is put in quotes. A cell
/// that a spreadsheet would take for a formula gets a `'` in front, which makes
/// it text: names and comments come from other people, and a formula can send
/// the rest of the table somewhere. Numbers stay, negative ones too.
///
/// [`crate::Files::write`] saves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Csv {
    text: String,
    separator: char,
}

impl Default for Csv {
    fn default() -> Self {
        Self::new()
    }
}

impl Csv {
    /// An empty table, with commas between the cells.
    pub fn new() -> Self {
        Self::separated_by(',')
    }

    /// With something else between the cells. Where numbers have a comma, as in
    /// most of Europe, Excel wants a `;`; `'\t'` is for what is pasted.
    pub fn separated_by(separator: char) -> Self {
        Self {
            text: String::new(),
            separator,
        }
    }

    /// Adds a row.
    pub fn row<T: AsRef<str>>(&mut self, cells: impl IntoIterator<Item = T>) {
        for (i, cell) in cells.into_iter().enumerate() {
            if i > 0 {
                self.text.push(self.separator);
            }
            self.cell(cell.as_ref());
        }
        self.text.push_str("\r\n");
    }

    fn cell(&mut self, cell: &str) {
        let guard = if is_formula(cell) { "'" } else { "" };
        let special = |c: char| c == self.separator || matches!(c, '"' | '\n' | '\r');
        // Some drop the spaces around a cell without quotes.
        let quotes = cell.contains(special) || cell.trim() != cell;
        if quotes {
            self.text.push('"');
        }
        self.text.push_str(guard);
        match quotes {
            true => self.text.push_str(&cell.replace('"', "\"\"")),
            false => self.text.push_str(cell),
        }
        if quotes {
            self.text.push('"');
        }
    }

    /// The table so far.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// As a file. It begins with the mark that tells Excel that it is UTF-8:
/// without it, every `é` is wrong there.
impl From<Csv> for Vec<u8> {
    fn from(csv: Csv) -> Self {
        let mut out = "\u{feff}".as_bytes().to_vec();
        out.extend_from_slice(csv.text.as_bytes());
        out
    }
}

/// Whether a spreadsheet would work it out, and it isn't just a number.
fn is_formula(cell: &str) -> bool {
    let Some(first) = cell.chars().next() else {
        return false;
    };
    if !matches!(first, '=' | '+' | '-' | '@' | '\t' | '\r' | '\n') {
        return false;
    }
    let digits = cell.bytes().any(|b| b.is_ascii_digit());
    let plain = |c: char| c.is_ascii_digit() || ".,% ".contains(c);
    let number = cell.parse::<f64>().is_ok() || cell[1..].chars().all(plain);
    !(matches!(first, '+' | '-') && digits && number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(cell: &str) -> String {
        let mut c = Csv::new();
        c.row([cell]);
        c.text().trim_end_matches("\r\n").to_string()
    }

    #[test]
    fn cells_are_quoted_where_they_must_be() {
        for (cell, want) in [
            ("", ""),
            ("a b", "a b"),
            ("a,b", "\"a,b\""),
            ("say \"hi\"", "\"say \"\"hi\"\"\""),
            ("two\nlines", "\"two\nlines\""),
            (" a", "\" a\""),
            ("a;b", "a;b"),
        ] {
            assert_eq!(one(cell), want);
        }
        let mut c = Csv::separated_by(';');
        c.row(["a;b", "1,5"]);
        c.row(Vec::<String>::new());
        assert_eq!(c.text(), "\"a;b\";1,5\r\n\r\n");
        assert_eq!(Vec::from(c)[..5], [0xEF, 0xBB, 0xBF, b'"', b'a']);
    }

    #[test]
    fn formulas_are_text() {
        for cell in [
            "=1+1", "+1+1", "-1+1", "-A1", "-", "@SUM(1)", "-inf", "+nan", "=-1", "-1-1", "+(1)",
        ] {
            assert_eq!(one(cell), format!("'{cell}"));
        }
        assert_eq!(one("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(one("\t=1"), "\"'\t=1\"");
        for number in [
            "-1",
            "+1.5",
            "-1,234.5",
            "-5 %",
            "-1e-5",
            "+49 30 12",
            "1-1",
            "a=b",
        ] {
            assert_eq!(one(number).trim_matches('"'), number);
        }
    }
}
