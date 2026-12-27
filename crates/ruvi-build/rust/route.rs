// `import "ruvi:route";`: which page of the app is open, and the way back.

/// The open page, for `<route path="...">`, `to="..."` and your own code.
#[derive(ruvi::Store)]
pub struct Route {
    /// Like `/orders/7`. A `v-model` can set it too, like that of a `<tab>`:
    /// that is remembered for the way back as well.
    #[ruvi(default = "/")]
    pub path: String,
    /// `path` as it was when last looked at.
    #[ruvi(default = "/")]
    seen: String,
    before: Vec<String>,
    after: Vec<String>,
}

impl Route {
    /// How many pages it remembers in each direction.
    const MOST: usize = 100;

    /// Opens a page. An empty path opens nothing, as with a link.
    pub fn go(&mut self, to: &str) {
        if !to.is_empty() {
            self.path = to.into();
            self.ruvi_refresh();
        }
    }

    /// Opens a page in place of this one, which `back` then leaves out: after
    /// a login, or for where the app starts.
    pub fn replace(&mut self, to: &str) {
        self.path = to.into();
        self.seen = self.path.clone();
    }

    /// The page before this one, if there is one.
    pub fn back(&mut self) {
        if let Some(to) = self.before.pop() {
            self.after.push(std::mem::replace(&mut self.seen, to));
            self.path = self.seen.clone();
        }
    }

    /// The page that `back` left.
    pub fn forward(&mut self) {
        if let Some(to) = self.after.pop() {
            self.before.push(std::mem::replace(&mut self.seen, to));
            self.path = self.seen.clone();
        }
    }

    pub fn can_back(&self) -> bool {
        !self.before.is_empty()
    }

    pub fn can_forward(&self) -> bool {
        !self.after.is_empty()
    }

    /// Remembers the page before, whatever changed `path`. ruvi calls it.
    pub fn ruvi_refresh(&mut self) {
        if self.path != self.seen {
            let was = std::mem::replace(&mut self.seen, self.path.clone());
            self.before.push(was);
            if self.before.len() > Self::MOST {
                self.before.remove(0);
            }
            self.after.clear();
        }
    }
}
