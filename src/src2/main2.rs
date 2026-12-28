mod cli;
mod cover;
mod data;
mod library;
mod models;
mod stats;

fn main() {
    if let Err(error) = cli::run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
