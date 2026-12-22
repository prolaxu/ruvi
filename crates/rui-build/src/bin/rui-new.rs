//! Creates a new rui app: a working todo list to start from.
//!
//! ```text
//! cargo run -p rui-build --bin rui-new -- ~/code/my-app
//! cd ~/code/my-app && cargo run
//! ```
//!
//! The app depends on this checkout of rui by path.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir] = args.as_slice() else {
        eprintln!("usage: rui-new DIR    (creates a new rui app in DIR)");
        return ExitCode::from(2);
    };
    match create(Path::new(dir)) {
        Ok(name) => {
            println!("Created {name} in {dir}. Run it with:\n\n    cd {dir} && cargo run\n");
            println!("The app is ui/app.rui: Rust in <rscript>, the page in <template>.");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("rui-new: {e}");
            ExitCode::FAILURE
        }
    }
}

fn create(dir: &Path) -> Result<String, String> {
    if dir.exists() && dir.read_dir().map_err(|e| e.to_string())?.next().is_some() {
        return Err(format!("{} exists and is not empty", dir.display()));
    }
    let name: String = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("the directory needs a name")?
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(format!(
            "'{name}' must start with a letter to be a crate name"
        ));
    }
    let title: String = name
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect::<Vec<_>>()
        .join(" ");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("cannot find rui's crates")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let path = |c: &str| crates.join(c).display().to_string().replace('\\', "/");

    let files: [(&str, String); 7] = [
        (
            "Cargo.toml",
            format!(
                r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
rui = {{ path = "{rui}" }}

[build-dependencies]
rui-build = {{ path = "{build}" }}

# Its own workspace, so it builds wherever it is.
[workspace]

[profile.release]
lto = true
codegen-units = 1
strip = true
"#,
                rui = path("rui"),
                build = path("rui-build"),
            ),
        ),
        ("build.rs", BUILD_RS.into()),
        ("ui/app.rui", APP_RUI.replace("{TITLE}", &title)),
        ("ui/components/todo-item.rui", TODO_ITEM_RUI.into()),
        ("tests/ui/todo-item.rui", TODO_ITEM_TEST_RUI.into()),
        ("tests/components.rs", COMPONENTS_RS.into()),
        ("src/main.rs", MAIN_RS.into()),
    ];
    for (file, text) in files {
        let p: PathBuf = dir.join(file);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    std::fs::write(dir.join(".gitignore"), "/target\n").map_err(|e| e.to_string())?;
    Ok(name)
}

const APP_RUI: &str = r##"<!-- The whole app: its state and actions in <rscript>, its page in <template>.
     rui:kit gives the theme and Quasar-style components like <btn> and <input>. -->
<rscript>
use rui::Items;

#[derive(rui::Store)]
pub struct Todos {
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
    // Getters: `&self` methods the page can show.
    pub fn left(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }

    pub fn any_done(&self) -> bool {
        self.items.iter().any(|t| t.done)
    }

    // Actions: `&mut self` methods the page calls with @click, @submit, ...
    pub fn add(&mut self) {
        let text = self.draft.trim();
        if !text.is_empty() {
            self.items.push(Todo { text: text.into(), done: false });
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
</rscript>

<import src="rui:kit" />
<import src="components/todo-item.rui" />

<template title="{TITLE}" width="720" height="640" min-width="420" min-height="420" bg="$bg">
    <page max="720">
        <heading title="{TITLE}" :sub="todos.left + ' left of ' + todos.items.len" />

        <card>
            <card-section>
                <row gap="8" align="center">
                    <input v-model="todos.draft" placeholder="What needs doing?"
                           @submit="todos.add" maxlength="80" autofocus />
                    <btn label="Add" @click="todos.add" />
                </row>

                <col gap="2">
                    <todo-item v-for="(todo, i) in todos.items" :text="todo.text" :done="todo.done"
                               @toggle="todos.toggle(i)" />
                </col>
                <empty-state v-if="todos.items.len == 0" title="Nothing to do" note="Type above and press Enter." />
            </card-section>
            <card-actions v-if="todos.any_done">
                <btn flat label="Clear done" @click="todos.clear_done" />
            </card-actions>
        </card>
    </page>
</template>
"##;

const BUILD_RS: &str = r#"fn main() {
    rui_build::compile("ui/app.rui");
    // A page per component that tests mount it on (tests/components.rs).
    rui_build::compile_dir("tests/ui");
}
"#;

const TODO_ITEM_RUI: &str = r##"<!-- <todo-item :text="..." :done="..." @toggle="..."> : one row of the list.
     A component file is like a Vue SFC: props and events in <rscript>, the
     look in <template>. -->
<import src="rui:kit" />

<rscript>
/// What the parent passes in, like Vue's `defineProps`.
#[derive(rui::Props)]
pub struct Props {
    pub text: String,
    pub done: bool,
}

/// What it tells the parent, like Vue's `defineEmits`.
#[derive(rui::Emits)]
pub enum Emits {
    Toggle,
}
</rscript>

<template>
    <item clickable @click="$emit('toggle')">
        <box width="20" height="20" radius="6" border="2 $line" :bg="done ? $primary : transparent" />
        <text class="body" :color="done ? $faint : $text">{{ text }}</text>
    </item>
</template>
"##;

const TODO_ITEM_TEST_RUI: &str = r##"<!-- Mounts <todo-item> with props, and counts the events it sends. -->
<import src="../../ui/components/todo-item.rui" />

<rscript>
#[derive(rui::Store)]
pub struct Events {
    pub toggled: u32,
}
</rscript>

<template title="todo-item">
    <col>
        <todo-item text="Buy milk" @toggle="events.toggled += 1" />
    </col>
</template>
"##;

const COMPONENTS_RS: &str = r#"//! Each component on a test page of its own (tests/ui/<component>.rui),
//! clicked and read the way a user would.

use rui::testing::Screen;

mod todo_item {
    rui::include_ui!("todo-item");
}

#[test]
fn todo_item_sends_toggle() {
    let mut s = Screen::new(todo_item::UiState::new());
    assert!(s.shows("Buy milk"));
    s.click("Buy milk");
    assert_eq!(s.ui().events.toggled, 1);
}
"#;

const MAIN_RS: &str = r#"//! The app is ui/app.rui: state and actions in its <rscript>, the page in
//! its <template>. This opens it.

rui::main!("app");

#[cfg(test)]
mod tests {
    use rui::testing::Screen;

    #[test]
    fn adds_and_finishes_todos() {
        let mut s = Screen::new(super::ui::UiState::new());
        assert!(s.shows("Nothing to do"));

        s.click("What needs doing?");
        s.type_text("Write tests");
        s.press(rui::NamedKey::Enter);
        assert!(s.shows("Write tests"), "{:?}", s.texts());
        assert!(!s.shows("Nothing to do"));

        s.click("Write tests");
        assert!(s.ui().todos.items[0].done);
        s.click("Clear done");
        assert!(s.ui().todos.items.is_empty());
    }
}
"#;
