use std::process::ExitCode;

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("stand: the stand runs only on macOS and Linux");
    ExitCode::from(2)
}

#[cfg(unix)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["run", script, out] => stand::run(script, out),
        ["cleanup", out] => stand::cleanup(out),
        ["watch", conf] => Ok(stand::watch(std::path::Path::new(conf), std::io::stdin())),
        _ => Err("usage: stand run SCRIPT.in OUTDIR | stand cleanup OUTDIR".to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", stand::report(&e));
            ExitCode::FAILURE
        }
    }
}
