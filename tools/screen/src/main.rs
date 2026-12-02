//! usage: screen [--attrs] DUMP.BIN
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (attrs, path) = match args.as_slice() {
        [p] => (false, p),
        [f, p] if f == "--attrs" => (true, p),
        _ => {
            eprintln!("usage: screen [--attrs] DUMP.BIN");
            return ExitCode::from(2);
        }
    };
    let result = std::fs::read(path)
        .map_err(|e| format!("{path}: {e}"))
        .and_then(|d| screen::decode(&d).map_err(|e| format!("{path}: dump has {} bytes, need {}", e.0, screen::SCREEN_BYTES)));
    match result {
        Ok(s) => {
            print!("{}", s.text_block());
            if attrs {
                print!("{}", s.attr_block());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
