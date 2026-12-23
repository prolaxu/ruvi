//! The board, and the card in hand.

/// How it is laid out: a column and its gap, a card and its gap, and where
/// the first card is.
const COLUMN: f32 = 216.0 + 16.0;
const CARD: f32 = 72.0 + 8.0;
const FIRST: (f32, f32) = (12.0, 52.0);

#[derive(ruvi::Store)]
pub struct Board {
    #[ruvi(max = 4)]
    pub columns: Vec<Column>,
    /// The column the card in hand is over, or -1.
    #[ruvi(default = -1)]
    pub over: i32,
    /// The card in hand, and where.
    pub carrying: bool,
    pub x: f32,
    pub y: f32,
    pub title: String,
    pub tag: String,
    pub color: ruvi::Color,
}

#[derive(ruvi::Item)]
pub struct Column {
    pub name: String,
    #[ruvi(max = 40)]
    pub cards: Vec<Task>,
}

#[derive(ruvi::Item)]
pub struct Task {
    pub title: String,
    pub tag: String,
    pub color: ruvi::Color,
    pub held: bool,
}

impl Board {
    pub fn init(&mut self) {
        let green = [0.204, 0.827, 0.6, 1.0];
        let blue = [0.22, 0.741, 0.973, 1.0];
        let amber = [0.984, 0.749, 0.141, 1.0];
        let task = |&(title, tag): &(&str, &str)| Task {
            title: title.into(),
            tag: tag.into(),
            color: match tag {
                "Flight" => blue,
                "Ground" => green,
                _ => amber,
            },
            held: false,
        };
        let column = |name: &str, tasks: &[(&str, &str)]| Column {
            name: name.into(),
            cards: tasks.iter().map(task).collect(),
        };
        self.columns = vec![
            column("To do", &[
                ("Check the fuel lines", "Ground"),
                ("Plan the second burn", "Flight"),
                ("Book the recovery ship", "Crew"),
                ("Print the checklists", "Crew"),
            ]),
            column("In progress", &[("Calibrate the gyros", "Flight"), ("Test the radio", "Ground")]),
            column("Review", &[("Heat shield report", "Ground")]),
            column("Done", &[("Pick the landing site", "Flight")]),
        ];
    }

    /// The pointer drags card `t` of column `c`.
    pub fn drag(&mut self, c: usize, t: usize, dx: f32, dy: f32, start: bool, end: bool) {
        if start {
            let task = &mut self.columns[c].cards[t];
            task.held = true;
            (self.title, self.tag, self.color) = (task.title.clone(), task.tag.clone(), task.color);
            self.x = c as f32 * COLUMN + FIRST.0;
            self.y = t as f32 * CARD + FIRST.1;
            self.carrying = true;
        }
        self.x += dx;
        self.y += dy;
        let last = self.columns.len() as i32 - 1;
        let to = (((self.x + COLUMN / 2.0) / COLUMN).floor() as i32).clamp(0, last);
        self.over = to;
        if end {
            let mut task = self.columns[c].cards.remove(t);
            task.held = false;
            let cards = &mut self.columns[to as usize].cards;
            let at = ((self.y - FIRST.1 + CARD / 2.0) / CARD).max(0.0) as usize;
            cards.insert(at.min(cards.len()), task);
            self.carrying = false;
            self.over = -1;
        }
    }
}
