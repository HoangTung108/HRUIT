fn main() {
    if let Err(error) = hruit::cli::run(std::env::args_os()) {
        eprintln!("hruit: {error}");
        std::process::exit(error.exit_code());
    }
}
