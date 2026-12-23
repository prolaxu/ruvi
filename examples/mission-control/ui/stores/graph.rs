//! Nodes, the wires between them, and what flows along those.

/// A node's size.
const NODE: (f32, f32) = (168.0, 72.0);

#[derive(ruvi::Store)]
pub struct Graph {
    #[ruvi(max = 200)]
    pub nodes: Vec<Node>,
    #[ruvi(max = 400)]
    pub wires: Vec<Wire>,
    #[ruvi(max = 1200)]
    pub dots: Vec<Dot>,
    /// The wire being pulled, from a node to the pointer.
    pub pulling: bool,
    pub from_x: f32,
    pub from_y: f32,
    pub to_x: f32,
    pub to_y: f32,
    /// Which nodes each wire joins.
    links: Vec<(usize, usize)>,
    time: f32,
}

#[derive(ruvi::Item)]
pub struct Node {
    pub name: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
}

#[derive(ruvi::Item)]
pub struct Wire {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

#[derive(ruvi::Item)]
pub struct Dot {
    pub x: f32,
    pub y: f32,
}

impl Graph {
    pub fn init(&mut self) {
        let node = |&(name, kind, x, y): &(&str, &str, f32, f32)| Node {
            name: name.into(),
            kind: kind.into(),
            x,
            y,
        };
        self.nodes = [
            ("Telemetry", "source", 60.0, 120.0),
            ("Ground radar", "source", 60.0, 300.0),
            ("Weather feed", "source", 60.0, 480.0),
            ("Decode", "transform", 340.0, 160.0),
            ("Fuse tracks", "join", 600.0, 260.0),
            ("Predict path", "model", 860.0, 180.0),
            ("Risk score", "model", 860.0, 380.0),
            ("Alerts", "sink", 1080.0, 520.0),
        ]
        .iter()
        .map(node)
        .collect();
        self.links = vec![(0, 3), (3, 4), (1, 4), (2, 6), (4, 5), (4, 6), (6, 7)];
        self.connect();
    }

    /// `count` nodes that lie over each other, each joined to the next: for
    /// measuring.
    pub fn fill(&mut self, count: usize) {
        self.nodes = (0..count)
            .map(|i| Node {
                name: format!("Node {i}"),
                kind: "step".into(),
                x: (i % 6) as f32 * 205.0 + 20.0,
                y: (i / 6) as f32 * 26.0 + 60.0,
            })
            .collect();
        self.links = (1..count).map(|i| (i - 1, i)).collect();
        self.connect();
    }

    /// The next frame: what flows moves on.
    pub fn step(&mut self) {
        self.time += 1.0 / 60.0;
        self.flow();
    }

    pub fn slide(&mut self, i: usize, dx: f32, dy: f32) {
        self.nodes[i].x += dx;
        self.nodes[i].y += dy;
        self.connect();
    }

    /// Pulls a wire out of node `i`; let go over another, it joins them.
    pub fn pull(&mut self, i: usize, dx: f32, dy: f32, start: bool, end: bool) {
        if start {
            (self.from_x, self.from_y) = out_of(&self.nodes[i]);
            (self.to_x, self.to_y) = (self.from_x, self.from_y);
        }
        self.pulling = !end;
        self.to_x += dx;
        self.to_y += dy;
        if end {
            let (x, y) = (self.to_x, self.to_y);
            let hit = self.nodes.iter().rposition(|n| {
                (n.x - 12.0..n.x + NODE.0).contains(&x) && (n.y..n.y + NODE.1).contains(&y)
            });
            if let Some(to) = hit.filter(|&to| to != i && !self.links.contains(&(i, to))) {
                self.links.push((i, to));
                self.connect();
            }
        }
    }

    /// Puts the wires where their nodes are.
    fn connect(&mut self) {
        let ends = self.links.iter().map(|&(a, b)| {
            let ((x1, y1), b) = (out_of(&self.nodes[a]), &self.nodes[b]);
            Wire { x1, y1, x2: b.x, y2: b.y + NODE.1 / 2.0 }
        });
        self.wires = ends.collect();
        self.flow();
    }

    /// Three dots along each wire, on the curve it is drawn as.
    fn flow(&mut self) {
        self.dots.clear();
        for w in &self.wires {
            for k in 0..3 {
                let t = (self.time * 0.35 + k as f32 / 3.0).fract();
                let s = 1.0 - t;
                let (near, far) = (s * s * s + 1.5 * s * s * t + 1.5 * s * t * t, s * s * s + 3.0 * s * s * t);
                self.dots.push(Dot {
                    x: w.x1 * near + w.x2 * (1.0 - near) - 3.0,
                    y: w.y1 * far + w.y2 * (1.0 - far) - 3.0,
                });
            }
        }
    }
}

fn out_of(n: &Node) -> (f32, f32) {
    (n.x + NODE.0, n.y + NODE.1 / 2.0)
}
