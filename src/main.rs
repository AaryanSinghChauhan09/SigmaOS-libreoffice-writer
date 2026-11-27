#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-libreoffice-writer", about = "LibreOffice Writer document processor integration for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-libreoffice-writer: no entries configured."),
        Commands::Status => println!("sigmaos-libreoffice-writer: ready."),
    }
}
