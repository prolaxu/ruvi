//! Made-up requests: 100,000 of them, some changing every frame.

const TOTAL: u32 = 100_000;
const SERVICES: [&str; 8] = [
    "checkout-api", "search-index", "user-profile", "image-resizer",
    "billing-worker", "session-cache", "mail-sender", "edge-gateway",
];
const REGIONS: [&str; 6] = ["eu-west", "eu-north", "us-east", "us-west", "ap-south", "sa-east"];

#[derive(ruvi::Store)]
pub struct Traces {
    /// Those that match `query`, in order.
    pub rows: Vec<Trace>,
    pub query: String,
    #[ruvi(default = "id")]
    pub by: String,
    pub down: bool,
    pub total: u32,
    pub picked: String,
    all: Vec<Trace>,
    #[ruvi(default = 0x2545_f491)]
    seed: u32,
    frame: u32,
}

#[derive(ruvi::Item)]
pub struct Trace {
    pub id: u32,
    pub service: &'static str,
    pub region: &'static str,
    pub status: u32,
    pub latency: f32,
}

impl Traces {
    pub fn init(&mut self) {
        self.total = TOTAL;
        for id in 0..TOTAL {
            let (service, region) = (self.random(8) as usize, self.random(6) as usize);
            let (status, latency) = self.outcome();
            self.all.push(Trace {
                id,
                service: SERVICES[service],
                region: REGIONS[region],
                status,
                latency,
            });
        }
        self.arrange();
    }

    fn random(&mut self, below: u32) -> u32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x % below
    }

    fn outcome(&mut self) -> (u32, f32) {
        let status = match self.random(100) {
            0..=1 => 503,
            2..=6 => 404,
            _ => 200,
        };
        let latency = 2.0 + self.random(1000) as f32 * self.random(1000) as f32 / 4000.0;
        (status, latency)
    }

    /// 200 requests change every frame, and take their place twice a second.
    pub fn step(&mut self) {
        for _ in 0..200 {
            let k = self.random(TOTAL) as usize;
            let (status, latency) = self.outcome();
            (self.all[k].status, self.all[k].latency) = (status, latency);
        }
        self.frame += 1;
        if self.frame.is_multiple_of(30) {
            self.arrange();
        }
    }

    pub fn sort(&mut self, by: &str) {
        self.down = self.by == by && !self.down;
        self.by = by.into();
        self.arrange();
    }

    pub fn pick(&mut self, i: usize) {
        let r = &self.rows[i];
        self.picked = format!("Request #{} to {}", r.id, r.service);
    }

    /// Searches and sorts.
    pub fn arrange(&mut self) {
        let query = self.query.trim().to_lowercase();
        let found = self
            .all
            .iter()
            .filter(|r| r.service.contains(&query) || r.region.contains(&query));
        self.rows.clear();
        self.rows.extend(found.cloned());
        let rows = &mut self.rows;
        match self.by.as_str() {
            "service" => rows.sort_by_key(|r| r.service),
            "region" => rows.sort_by_key(|r| r.region),
            "status" => rows.sort_by_key(|r| r.status),
            "latency" => rows.sort_by(|a, b| a.latency.total_cmp(&b.latency)),
            _ => {}
        }
        if self.down {
            rows.reverse();
        }
    }
}
