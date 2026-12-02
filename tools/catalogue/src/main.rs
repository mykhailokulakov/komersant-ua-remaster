use catalogue::CatalogueError;
use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().collect();
    let command = match a.get(1).map(String::as_str) {
        Some("generate") => generate,
        Some("check") => check,
        Some("complete") => complete,
        _ => return fail("usage: catalogue generate|check|complete [ROOT [CATALOGUE_DIR]]"),
    };
    let root = PathBuf::from(a.get(2).map_or(".", |s| s.as_str()));
    let dir = a
        .get(3)
        .map_or_else(|| root.join("spec/catalogue"), PathBuf::from);
    match command(&root, &dir) {
        Ok(code) => code,
        Err(e) => fail(&e.to_string()),
    }
}

fn generate(root: &Path, dir: &Path) -> Result<ExitCode, CatalogueError> {
    let merged = catalogue::merge(catalogue::load_parts(dir)?, &catalogue::extract(root)?)?;
    catalogue::write(dir, &merged)?;
    catalogue::write_screen_image(root, dir)?;
    println!(
        "wrote {} entries",
        merged.iter().map(Vec::len).sum::<usize>()
    );
    Ok(ExitCode::SUCCESS)
}

fn check(root: &Path, dir: &Path) -> Result<ExitCode, CatalogueError> {
    let fresh = catalogue::extract(root)?;
    let committed = catalogue::load(dir)?;
    let mut problems = catalogue::check(&fresh, &committed);
    problems.extend(catalogue::screen_image_problems(root, dir));
    let remake = catalogue::load_remake(dir)?;
    problems.extend(catalogue::check_remake(&remake, &committed));
    let gloss =
        fs::read_to_string(root.join("spec/glossary.md")).map_err(|e| CatalogueError::Io {
            path: "spec/glossary.md".into(),
            message: e.to_string(),
        })?;
    let lint = catalogue::lint(
        &[committed.as_slice(), remake.as_slice()].concat(),
        &catalogue::glossary(&gloss),
        &catalogue::ds_caps(root)?,
        &catalogue::width_exempt(dir)?,
    );
    lint.warnings.iter().for_each(|w| eprintln!("warning: {}", printable::printable(w)));
    problems.extend(lint.errors);
    problems.iter().for_each(|p| eprintln!("{}", printable::printable(p)));
    if problems.is_empty() {
        println!("catalogue ok: {} entries", committed.len());
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

/// S6.4: `check`, and the quoted game text of the decompile notes and the typed-constant region against the catalogue.
fn complete(root: &Path, dir: &Path) -> Result<ExitCode, CatalogueError> {
    let committed = catalogue::load(dir)?;
    let mut problems = catalogue::check(&catalogue::extract(root)?, &committed);
    problems.extend(catalogue::complete(root, dir, &committed)?);
    problems.iter().for_each(|p| eprintln!("{}", printable::printable(p)));
    if problems.is_empty() {
        println!("catalogue complete: {} entries", committed.len());
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("catalogue: {}", printable::printable_lines(msg));
    ExitCode::FAILURE
}
