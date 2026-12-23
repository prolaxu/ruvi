//! The rows of a table, sorted by the column that was clicked.

#[derive(ruvi::Store)]
pub struct People {
    #[ruvi(max = 20)]
    #[ruvi(default = vec![
        Person::new("Ada", "Engineer", 98),
        Person::new("Alan", "Mathematician", 95),
        Person::new("Grace", "Admiral", 97),
    ])]
    pub all: Vec<Person>,
    /// The column it is sorted by.
    #[ruvi(default = "name")]
    pub by: String,
    pub down: bool,
    #[ruvi(default = "Alan")]
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct Person {
    pub name: String,
    pub role: String,
    pub score: i32,
}

impl Person {
    fn new(name: &str, role: &str, score: i32) -> Self {
        Self { name: name.into(), role: role.into(), score }
    }
}

impl People {
    pub fn sort_name(&mut self) {
        self.sort("name", |a, b| a.name.cmp(&b.name));
    }

    pub fn sort_role(&mut self) {
        self.sort("role", |a, b| a.role.cmp(&b.role));
    }

    pub fn sort_score(&mut self) {
        self.sort("score", |a, b| a.score.cmp(&b.score));
    }

    pub fn pick(&mut self, i: usize) {
        self.picked = self.all[i].name.clone();
    }

    /// The same column again turns it around.
    fn sort(&mut self, by: &str, order: fn(&Person, &Person) -> std::cmp::Ordering) {
        self.down = self.by == by && !self.down;
        self.by = by.into();
        self.all.sort_by(order);
        if self.down {
            self.all.reverse();
        }
    }
}
