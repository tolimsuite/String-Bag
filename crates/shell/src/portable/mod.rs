mod compose;
mod desk;
mod dock;
mod host;
mod present;
mod single;
mod surfaces;

const HELP: &str = "string-bag-smooth [option]
  (nothing)       start the Smooth bar and take over the Dock on macOS
  --try           start above the Dock without changing the Dock
  --restore       put the macOS Dock back the way it was
  --render        draw a view into a file
  --version
  --help";

pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--guard-dock") => {
            let Some(pid) = args.get(1).and_then(|p| p.parse::<i32>().ok()) else {
                eprintln!("--guard-dock needs a process id");
                std::process::exit(2);
            };
            let Some(state) = args.get(2) else {
                eprintln!("--guard-dock needs a state file");
                std::process::exit(2);
            };
            dock::guard(pid, state);
        }
        Some("--restore") => {
            if dock::restore_offline() {
                println!("The Dock settings are back.");
            } else {
                println!("Nothing to restore.");
            }
        }
        Some("--render") => {
            if let Err(e) = crate::render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("--version") => println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")),
        Some("--help" | "-h" | "/?") => println!("{HELP}"),
        None => run_host(false),
        Some("--try") => run_host(true),
        Some(other) => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

// Only the bar host holds the instance lock; the guard child, --restore, --render, and help stay available beside it.
fn run_host(try_mode: bool) {
    let _instance = match single::SingleInstance::acquire() {
        Ok(instance) => instance,
        Err(single::LockError::AlreadyRunning) => {
            eprintln!("String Bag is already running.");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("could not lock the instance file: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = host::run(try_mode) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
