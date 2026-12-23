//! ```text
//! db-client                a list of your connections
//! db-client shop.db        opens a SQLite file
//! db-client shop.db users  and a table of it
//! db-client --sample       makes a small shop to try things on, and opens it
//! ```

// No console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use db_client::db::{Kind, Target};
use db_client::{sample, saved, ui, App};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = ui::UiState::new();
    let folder = saved::folder();
    let file = match std::env::args().nth(1) {
        Some(a) if a == "--sample" => {
            let dir = folder.clone().unwrap_or_else(std::env::temp_dir);
            std::fs::create_dir_all(&dir)?;
            let file = dir.join("sample-shop.db");
            if !file.exists() {
                sample::create(&file)?;
            }
            Some(file)
        }
        a => a.map(PathBuf::from),
    };
    state.client.home = std::env::var_os("HOME").map(PathBuf::from);
    state.client.load(folder);
    if let Some(f) = file {
        let target = Target {
            name: f
                .file_name()
                .map_or(String::new(), |n| n.to_string_lossy().into_owned()),
            kind: Kind::Sqlite,
            file: f.canonicalize().unwrap_or(f).display().to_string(),
            ..Target::default()
        };
        state.client.first = std::env::args().nth(2);
        state.client.connect(target, String::new());
    }
    Ok(ruvi::launch(ui::WINDOW, state, App)?)
}
