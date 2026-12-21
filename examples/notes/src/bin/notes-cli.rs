//! Simple notes CRUD app backed by a local SQLite file.
//!
//! ```text
//! cargo run -p notes --bin notes-cli -- list
//! cargo run -p notes --bin notes-cli -- add "Buy milk" "2 liters"
//! cargo run -p notes --bin notes-cli -- get 1
//! cargo run -p notes --bin notes-cli -- update 1 "Buy oat milk" "1 liter"
//! cargo run -p notes --bin notes-cli -- delete 1
//! cargo run -p notes --bin notes-cli
//! ```
//!
//! The database path defaults to `notes.db` in the working directory.
//! Set `NOTES_DB` to use a different file.

use notes::{db_path, Note, Store};
use std::env;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn print_note(note: &Note) {
    println!("#{}  {}", note.id, note.title);
    println!("    {}", note.body);
    println!("    updated {}", note.updated_at);
}

fn print_list(notes: &[Note]) {
    if notes.is_empty() {
        println!("No notes yet.");
        return;
    }
    for note in notes {
        print_note(note);
        println!();
    }
}

enum Command {
    Add {
        title: String,
        body: String,
    },
    List,
    Get {
        id: i64,
    },
    Update {
        id: i64,
        title: String,
        body: String,
    },
    Delete {
        id: i64,
    },
    Help,
}

fn parse_args(args: &[String]) -> Result<Option<Command>, String> {
    if args.is_empty() {
        return Ok(None);
    }
    match args[0].as_str() {
        "add" => {
            let title = args.get(1).ok_or("usage: notes-cli add <title> <body>")?;
            let body = args.get(2).ok_or("usage: notes-cli add <title> <body>")?;
            Ok(Some(Command::Add {
                title: title.clone(),
                body: body.clone(),
            }))
        }
        "list" => Ok(Some(Command::List)),
        "get" => {
            let id = parse_id(args.get(1), "usage: notes-cli get <id>")?;
            Ok(Some(Command::Get { id }))
        }
        "update" => {
            let id = parse_id(args.get(1), "usage: notes-cli update <id> <title> <body>")?;
            let title = args
                .get(2)
                .ok_or("usage: notes-cli update <id> <title> <body>")?;
            let body = args
                .get(3)
                .ok_or("usage: notes-cli update <id> <title> <body>")?;
            Ok(Some(Command::Update {
                id,
                title: title.clone(),
                body: body.clone(),
            }))
        }
        "delete" => {
            let id = parse_id(args.get(1), "usage: notes-cli delete <id>")?;
            Ok(Some(Command::Delete { id }))
        }
        "help" | "--help" | "-h" => Ok(Some(Command::Help)),
        other => Err(format!("unknown command '{other}'. Try: notes-cli help")),
    }
}

fn parse_id(raw: Option<&String>, usage: &str) -> Result<i64, String> {
    let raw = raw.ok_or(usage)?;
    raw.parse::<i64>()
        .map_err(|_| format!("id must be a number ({usage})"))
}

fn run_command(store: &Store, command: Command) -> Result<(), String> {
    match command {
        Command::Help => {
            print_help();
            Ok(())
        }
        Command::Add { title, body } => {
            let note = store.create(&title, &body).map_err(|e| e.to_string())?;
            println!("Created note #{}", note.id);
            Ok(())
        }
        Command::List => {
            let notes = store.list().map_err(|e| e.to_string())?;
            print_list(&notes);
            Ok(())
        }
        Command::Get { id } => {
            match store.get(id).map_err(|e| e.to_string())? {
                Some(note) => print_note(&note),
                None => println!("No note with id {id}."),
            }
            Ok(())
        }
        Command::Update { id, title, body } => {
            match store.update(id, &title, &body).map_err(|e| e.to_string())? {
                Some(note) => {
                    println!("Updated note #{}", note.id);
                    print_note(&note);
                }
                None => println!("No note with id {id}."),
            }
            Ok(())
        }
        Command::Delete { id } => {
            if store.delete(id).map_err(|e| e.to_string())? {
                println!("Deleted note #{id}.");
            } else {
                println!("No note with id {id}.");
            }
            Ok(())
        }
    }
}

fn print_help() {
    println!(
        "\
Notes CRUD (SQLite)

  notes-cli                         interactive menu
  notes-cli add <title> <body>      create a note
  notes-cli list                    list every note
  notes-cli get <id>                show one note
  notes-cli update <id> <title> <body>
  notes-cli delete <id>             remove a note

Database: {} (override with NOTES_DB)",
        db_path()
    );
}

fn prompt(label: &str) -> Result<String, io::Error> {
    print!("{label}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn interactive(store: &Store) -> Result<(), String> {
    println!("Notes — database {}", db_path());
    loop {
        println!();
        println!("1) list   2) add   3) get   4) update   5) delete   6) quit");
        let choice = prompt("> ").map_err(|e| e.to_string())?;
        match choice.as_str() {
            "1" | "list" => run_command(store, Command::List)?,
            "2" | "add" => {
                let title = prompt("title: ").map_err(|e| e.to_string())?;
                let body = prompt("body: ").map_err(|e| e.to_string())?;
                if title.is_empty() {
                    println!("Title is required.");
                    continue;
                }
                run_command(store, Command::Add { title, body })?;
            }
            "3" | "get" => {
                let id = prompt("id: ").map_err(|e| e.to_string())?;
                let id = id
                    .parse::<i64>()
                    .map_err(|_| "id must be a number".to_string())?;
                run_command(store, Command::Get { id })?;
            }
            "4" | "update" => {
                let id = prompt("id: ").map_err(|e| e.to_string())?;
                let id = id
                    .parse::<i64>()
                    .map_err(|_| "id must be a number".to_string())?;
                let title = prompt("new title: ").map_err(|e| e.to_string())?;
                let body = prompt("new body: ").map_err(|e| e.to_string())?;
                if title.is_empty() {
                    println!("Title is required.");
                    continue;
                }
                run_command(store, Command::Update { id, title, body })?;
            }
            "5" | "delete" => {
                let id = prompt("id: ").map_err(|e| e.to_string())?;
                let id = id
                    .parse::<i64>()
                    .map_err(|_| "id must be a number".to_string())?;
                run_command(store, Command::Delete { id })?;
            }
            "6" | "q" | "quit" | "" => return Ok(()),
            _ => println!("Pick 1–6."),
        }
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--") {
        args.remove(0);
    }

    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(2);
        }
    };

    let path = db_path();
    if let Some(parent) = PathBuf::from(&path).parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                eprintln!("could not create database directory: {err}");
                return ExitCode::from(1);
            }
        }
    }

    let store = match Store::open(&path) {
        Ok(store) => store,
        Err(err) => {
            eprintln!("could not open database '{path}': {err}");
            return ExitCode::from(1);
        }
    };

    let result = match command {
        Some(command) => run_command(&store, command),
        None => {
            if atty_stdin() {
                interactive(&store)
            } else {
                print_help();
                Ok(())
            }
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}

fn atty_stdin() -> bool {
    use std::os::unix::io::AsRawFd;
    extern "C" {
        fn isatty(fd: i32) -> i32;
    }
    unsafe { isatty(io::stdin().as_raw_fd()) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands() {
        let add = parse_args(&["add".into(), "Title".into(), "Body".into()])
            .unwrap()
            .unwrap();
        match add {
            Command::Add { title, body } => {
                assert_eq!(title, "Title");
                assert_eq!(body, "Body");
            }
            _ => panic!("expected add"),
        }
        assert!(parse_args(&["list".into()]).unwrap().is_some());
        assert!(parse_args(&[]).unwrap().is_none());
        assert!(parse_args(&["nope".into()]).is_err());
        assert!(parse_args(&["get".into(), "abc".into()]).is_err());
    }
}
