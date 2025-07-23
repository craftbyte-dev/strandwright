use std::process::ExitCode;

/// Stack for the thread the command line runs on. The derived parser for every command is
/// deep in a debug build, and Windows gives a program's main thread only a megabyte, which
/// it overflows; a thread of its own with room to spare runs the same on every system.
const STACK: usize = 16 * 1024 * 1024;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let worker = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let mut out = std::io::stdout().lock();
            match strandwright::cli::run(&args, &mut out) {
                Ok(code) => code,
                Err(e) => {
                    eprintln!("strandwright: {e}");
                    2
                }
            }
        });
    match worker.map(|w| w.join()) {
        Ok(Ok(code)) => ExitCode::from(code),
        _ => {
            eprintln!("strandwright: the command stopped unexpectedly");
            ExitCode::from(2)
        }
    }
}
