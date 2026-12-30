fn main() {
    let exit_code = disk_usage_tui::cli::run(
        std::env::args(),
        std::io::stdin(),
        std::io::stdout(),
        std::io::stderr(),
    );
    std::process::exit(exit_code);
}
