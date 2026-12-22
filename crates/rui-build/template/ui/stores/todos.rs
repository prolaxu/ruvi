//! The todo list. A store in its own file is shared: every page that has
//! `<rscript src="../stores/todos.rs" />` shows the same one, as `todos`.

use rui::Items;

#[derive(rui::Store)]
pub struct Todos {
    /// What is typed in the field.
    pub draft: String,
    #[rui(max = 200)]
    pub items: Vec<Todo>,
}

#[derive(rui::Item)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

impl Todos {
    // Getters: `&self` methods a page can show.
    pub fn left(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }

    pub fn any_done(&self) -> bool {
        self.items.iter().any(|t| t.done)
    }

    // Actions: `&mut self` methods a page calls with @click, @submit, ...
    pub fn add(&mut self) {
        let text = self.draft.trim();
        if !text.is_empty() {
            self.items.push(Todo {
                text: text.into(),
                done: false,
            });
            self.draft.clear();
        }
    }

    /// Inside v-for, an action can take the clicked item's index.
    pub fn toggle(&mut self, index: usize) {
        self.items.edit(index, |t| t.done = !t.done);
    }

    pub fn clear_done(&mut self) {
        self.items.retain(|t| !t.done);
    }
}
