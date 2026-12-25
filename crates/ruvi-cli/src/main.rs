use ruvi_cli::term::{bold, cyan, dim, fail, misused, nearest};
use ruvi_cli::{check, new, pack};
use std::process::ExitCode;

/// Each command, what follows it, and what it does.
const COMMANDS: &[(&str, &str, &str)] = &[
    (
        "new",
        "<folder>",
        "Make an app, with two pages, a store and tests",
    ),
    (
        "dev",
        "",
        "Run the app, and again after each change, with its state kept",
    ),
    (
        "check",
        "",
        "Look for mistakes in the .rui files and on the first page",
    ),
    (
        "android",
        "",
        "Make an .apk, and start it on a phone with --run",
    ),
    ("ios", "", "Make an app for the iOS simulator, on a Mac"),
];

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        help();
        return ExitCode::SUCCESS;
    }
    let command = args.remove(0);
    let asked = args.iter().any(|a| a == "-h" || a == "--help");
    match command.as_str() {
        "-h" | "--help" | "help" => help(),
        "-V" | "--version" | "version" => println!("ruvi {}", env!("CARGO_PKG_VERSION")),
        "new" if asked => println!("{}", new::HELP),
        "dev" if asked => println!("{DEV}"),
        "check" if asked => println!("{}", check::HELP),
        "android" | "ios" if asked => println!("{}", pack::HELP),
        "new" => return new::run(&args),
        "dev" => return dev(args),
        "check" => return check::run(args),
        "android" | "ios" => return pack::run(&command, args),
        _ => return unknown(&command),
    }
    ExitCode::SUCCESS
}

fn help() {
    println!("{} {}", bold("ruvi"), env!("CARGO_PKG_VERSION"));
    println!("Native apps in Rust, written like Vue\n");
    println!("{} ruvi <command> [options]\n", bold("Usage:"));
    println!("{}", bold("Commands:"));
    for (name, what, does) in COMMANDS {
        // Padded before it is painted: colors have a width too.
        let gap = " ".repeat(18 - name.len() - what.len());
        println!("  {} {}{gap}{does}", cyan(name), dim(what));
    }
    println!("\n{}", dim("`ruvi <command> --help` says more about one."));
    println!(
        "{}",
        dim("Guide: https://prolaxu.github.io/ruvi/docs/guide.html")
    );
}

fn unknown(command: &str) -> ExitCode {
    let names: Vec<&str> = COMMANDS.iter().map(|c| c.0).collect();
    let instead = match command {
        "run" | "start" | "serve" => {
            "`ruvi dev` runs the app, and `cargo run` does without the tools".into()
        }
        "build" => "`cargo build --release` makes the program to ship".into(),
        "test" => "`cargo test` runs the app's tests".into(),
        "init" | "create" => "`ruvi new <folder>` makes an app".into(),
        _ => match nearest(command, &names) {
            Some(name) => format!("did you mean `ruvi {name}`?"),
            None => "`ruvi --help` lists them".into(),
        },
    };
    misused(format!("there is no command `{command}`; {instead}"))
}

const DEV: &str = "\
Runs the app in this folder, and again after every change you save. The app
keeps its state, and a second window has the tools: elements, state, events,
problems and network requests.

Usage: ruvi dev [--no-window] [cargo build options, like -p my-app]

  --no-window   only run the app, and print to the terminal

Builds leave the computer usable: they run at the lowest priority, on at most
half of the cores, with 2 GB of free memory for each. -j 12 or CARGO_BUILD_JOBS
set the number of jobs, and RUVI_DEV_NICE=0 the normal priority.";

fn dev(mut args: Vec<String>) -> ExitCode {
    let all = args.len();
    args.retain(|a| a != "--no-window");
    let done = match (ruvi_cli::in_a_package(), args.len() < all) {
        (Err(e), _) => Err(e.into()),
        (_, true) => terminal(args),
        (_, false) => window(args),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}

/// The app, with messages in the terminal.
fn terminal(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    use ruvi_cli::runner::{Message, Runner};
    let (_orders, inbox) = std::sync::mpsc::channel();
    let runner = Runner::new(args, false, |m| {
        match m {
            Message::Status(s) => println!("{} {s}", ruvi_cli::term::green("ruvi")),
            Message::Problem(s) => ruvi_cli::term::error(s),
            _ => {}
        }
        true
    })?;
    runner.run(inbox);
    Ok(())
}

/// The app, and the tools in a window of their own.
fn window(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    use ruvi_cli::runner::{Order, Runner};
    use ruvi_cli::ui;
    let mut view = ui::UiState::new();
    let (orders, inbox) = std::sync::mpsc::channel();
    let messages = view.tools.connect(orders.clone());
    let runner = Runner::new(args, true, move |m| messages.send(m))?;
    let running = std::thread::spawn(move || runner.run(inbox));
    let done = ruvi::launch(ui::WINDOW, view, ruvi_cli::pointer::Pointer);
    let _ = orders.send(Order::Stop);
    let _ = running.join();
    Ok(done?)
}
