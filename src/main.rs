use std::path::PathBuf;

fn main() {
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    if let Err(error) = zl_editor::run(file) {
        eprintln!("{error}");
        std::process::exit(1)
    };
}
