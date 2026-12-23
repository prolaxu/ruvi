//! The counter store. `pub` fields are state, `&self` methods are getters
//! and `&mut self` methods are actions; `app.rui` shows and calls them.

#[derive(ruvi::Store)]
pub struct Counter {
    pub count: i32,
    #[ruvi(default = 1)]
    pub step: i32,
    #[ruvi(max = 4)]
    pub steps: Vec<Step>,
    #[ruvi(max = 6)]
    pub history: Vec<Change>,
}

#[derive(ruvi::Item)]
pub struct Step {
    pub value: i32,
}

#[derive(ruvi::Item)]
pub struct Change {
    pub text: String,
    pub up: bool,
}

impl Counter {
    /// Runs once, before the window opens.
    pub fn init(&mut self) {
        self.steps = [1, 2, 5, 10].map(|value| Step { value }).into();
    }

    // Getters.
    pub fn double(&self) -> i32 {
        self.count * 2
    }

    pub fn parity(&self) -> &str {
        if self.count % 2 == 0 { "even" } else { "odd" }
    }

    pub fn busy(&self) -> bool {
        !self.history.is_empty()
    }

    // Actions.
    pub fn increment(&mut self) {
        self.change(self.step);
    }

    pub fn decrement(&mut self) {
        self.change(-self.step);
    }

    pub fn reset(&mut self) {
        self.count = 0;
        self.history.clear();
    }

    /// Gets the clicked item's index, because it is called inside `v-for`.
    pub fn pick_step(&mut self, index: usize) {
        self.step = self.steps[index].value;
    }

    fn change(&mut self, by: i32) {
        self.count += by;
        let sign = if by > 0 { "+" } else { "−" };
        let text = format!("{sign} {} → {}", by.abs(), self.count);
        self.history.insert(0, Change { text, up: by > 0 });
        self.history.truncate(Self::HISTORY_MAX);
    }
}
