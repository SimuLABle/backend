use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let secrets_dir = Path::new(&env::current_dir().unwrap()).join("secrets");
    let template_dir = secrets_dir.join("template");

    if !secrets_dir.is_dir() {
        eprintln!("The secret directory path is not a directory at {secrets_dir:?}");
        return ExitCode::FAILURE;
    }

    if !template_dir.is_dir() {
        eprintln!("Could not found the template directory from {template_dir:?}");
        return ExitCode::FAILURE;
    }

    for entry in template_dir.read_dir().unwrap().flatten() {
        let _ = fs::copy(
            entry.path(),
            secrets_dir.join(entry.path().file_stem().unwrap()),
        );
    }

    ExitCode::SUCCESS
}
