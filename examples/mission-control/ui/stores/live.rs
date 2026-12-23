//! Made-up readings: four lines and a heatmap.

/// Points across a line, and the cells of the heatmap.
const POINTS: usize = 240;
const COLUMNS: usize = 60;
const ROWS: usize = 24;

const COLORS: [ruvi::Color; 4] = [
    [0.545, 0.608, 1.0, 1.0],
    [0.22, 0.741, 0.973, 1.0],
    [0.204, 0.827, 0.6, 1.0],
    [0.984, 0.749, 0.141, 1.0],
];

#[derive(ruvi::Store)]
pub struct Live {
    pub cpu: f32,
    pub memory: f32,
    pub network: f32,
    pub disk: f32,
    #[ruvi(max = 8)]
    #[ruvi(default = (0..5).map(|i| Rule { at: i as f32 * 25.0 }).collect::<Vec<_>>())]
    pub grid: Vec<Rule>,
    /// The lines, as the pieces between their points.
    #[ruvi(max = 956)]
    pub lines: Vec<Piece>,
    #[ruvi(max = 1440)]
    pub cells: Vec<Cell>,
    time: f32,
}

#[derive(ruvi::Item)]
pub struct Rule {
    pub at: f32,
}

/// In percent of the chart.
#[derive(ruvi::Item)]
pub struct Piece {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub color: ruvi::Color,
}

#[derive(ruvi::Item)]
pub struct Cell {
    /// Percent across, pixels down.
    pub x: f32,
    pub y: f32,
    pub heat: f32,
}

/// Line `k` at time `t`, 0 to 1.
fn reading(k: usize, t: f32) -> f32 {
    let k = k as f32;
    let slow = (t * (0.7 + k * 0.23) + k * 1.7).sin();
    let fast = (t * (3.1 + k * 1.1) + k).sin() * (t * 0.9 + k).cos();
    (0.5 + 0.24 * slow + 0.16 * fast).clamp(0.0, 1.0)
}

impl Live {
    pub fn init(&mut self) {
        self.step();
    }

    /// The next frame.
    pub fn step(&mut self) {
        self.time += 1.0 / 60.0;
        let t = self.time;
        self.lines.clear();
        for (k, color) in COLORS.into_iter().enumerate() {
            let at = |p: usize| {
                let ago = (POINTS - 1 - p) as f32 / 60.0;
                let x = p as f32 / (POINTS - 1) as f32 * 100.0;
                (x, 100.0 - reading(k, t - ago) * 100.0)
            };
            self.lines.extend((1..POINTS).map(|p| {
                let ((x1, y1), (x2, y2)) = (at(p - 1), at(p));
                Piece { x1, y1, x2, y2, color }
            }));
        }
        self.cells.clear();
        for r in 0..ROWS {
            for c in 0..COLUMNS {
                let (x, y) = (c as f32, r as f32);
                let wave = (x * 0.21 + t * 1.6).sin() + (y * 0.45 - t).cos() + ((x + y) * 0.13 + t * 0.7).sin();
                self.cells.push(Cell {
                    x: x / COLUMNS as f32 * 100.0,
                    y: y * 10.0,
                    heat: (wave / 6.0 + 0.5).clamp(0.0, 1.0),
                });
            }
        }
        self.cpu = reading(0, t) * 100.0;
        self.memory = reading(1, t) * 100.0;
        self.network = reading(2, t) * 80.0;
        self.disk = reading(3, t) * 40.0;
    }
}
