use rui_dev::runner::{Message, Order, Runner};
use rui_dev::{check, ui};
use std::process::ExitCode;
use std::sync::mpsc::channel;

const HELP: &str = "\
Runs the rui app in this folder, and again after every change you save. The
app keeps its state, and a second window has the tools: elements, state,
events, problems and network requests.

Usage: rui-dev [--no-window] [cargo build options, like -p my-app]
       rui-dev check [--hints] [cargo build options]

  --no-window   only run the app and print to the terminal
  check         look the app's first page over without opening it, in windows
                of several widths; fails if something is wrong
  --hints       with check: list hints too";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut flag = |name: &str| {
        let at = args.iter().position(|a| a == name);
        at.map(|i| args.remove(i)).is_some()
    };
    if flag("-h") || flag("--help") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let (no_window, hints) = (flag("--no-window"), flag("--hints"));
    if args.first().is_some_and(|a| a == "check") {
        return check::run(&args[1..], hints);
    }
    match if no_window {
        terminal(args)
    } else {
        window(args)
    } {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rui-dev: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The app, with messages in the terminal.
fn terminal(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let (_orders, inbox) = channel();
    let runner = Runner::new(args, false, |m| {
        match m {
            Message::Status(s) => println!("rui-dev: {s}"),
            Message::Problem(s) => eprintln!("rui-dev: {s}"),
            _ => {}
        }
        true
    })?;
    runner.run(inbox);
    Ok(())
}

/// The app, and the tools in a window of their own.
fn window(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let mut view = ui::UiState::new();
    let (orders, inbox) = channel();
    let messages = view.tools.connect(orders.clone());
    let runner = Runner::new(args, true, move |m| messages.send(m))?;
    let running = std::thread::spawn(move || runner.run(inbox));
    let done = rui::launch(ui::WINDOW, view, ());
    let _ = orders.send(Order::Stop);
    let _ = running.join();
    Ok(done?)
}
