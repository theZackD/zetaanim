fn main() {
    if let Err(error) = zl_editor::run() {
        eprintln!("{error}");
        std::process::exit(1)
    };
}
