//! Groups of tasks, shared by the pages that show them.

#[derive(ruvi::Store)]
pub struct Tasks {
    /// Groups of tasks: a list in each row of a list.
    #[ruvi(max = 8)]
    #[ruvi(default = vec![
        Group::new("Today", true, &["Write the docs", "Review the pull request"]),
        Group::new("Later", true, &["Plan the release", "Draw new icons", "Tidy the kit"]),
    ])]
    pub groups: Vec<Group>,
}

#[derive(ruvi::Item)]
pub struct Group {
    pub name: String,
    pub open: bool,
    #[ruvi(max = 12)]
    pub tasks: Vec<Task>,
}

#[derive(ruvi::Item)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

impl Group {
    fn new(name: &str, open: bool, tasks: &[&str]) -> Self {
        Self {
            name: name.into(),
            open,
            tasks: tasks.iter().map(|t| Task { title: (*t).into(), done: false }).collect(),
        }
    }
}

impl Tasks {
    pub fn fold(&mut self, group: usize) {
        self.groups[group].open = !self.groups[group].open;
    }

    pub fn toggle(&mut self, group: usize, task: usize) {
        let t = &mut self.groups[group].tasks[task];
        t.done = !t.done;
    }
}
