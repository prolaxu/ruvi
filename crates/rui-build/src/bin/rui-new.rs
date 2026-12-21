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

    let files: [(&str, String); 4] = [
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
        (
            "build.rs",
            "fn main() {\n    rui_build::compile(\"ui/app.rui\");\n}\n".into(),
        ),
        ("ui/app.rui", APP_RUI.replace("{TITLE}", &title)),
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
                    <item v-for="(todo, i) in todos.items" clickable @click="todos.toggle(i)">
                        <box width="20" height="20" radius="6" border="2 $line"
                             :bg="todo.done ? $primary : transparent" />
                        <text class="body" :color="todo.done ? $faint : $text">{{ todo.text }}</text>
                    </item>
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

const MAIN_RS: &str = r#"//! The app is ui/app.rui: state and actions in its <rscript>, the page in
//! its <template>. This opens it.

rui::main!("app");
"#;
