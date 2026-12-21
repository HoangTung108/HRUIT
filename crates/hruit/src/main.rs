fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let should_wait = args.len() == 1 || args.iter().any(|arg| arg == "--wait");
    if let Err(error) = hruit::cli::run(
        args.iter()
            .filter(|arg| arg.as_os_str() != "--wait")
            .cloned(),
    ) {
        eprintln!("hruit: {error}");
        std::process::exit(error.exit_code());
    }
    if should_wait {
        hruit::console::delay_for_display(5);
    }
}
