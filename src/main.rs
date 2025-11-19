mod commands;

use clap::{Parser, Subcommand};

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(name = "orbital")]
#[command(about = "Orbital CLI - Modern Rust based tool", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    New { folder: String },
    Whoami,
    Login,
    Logout,
    Wakeup,
}
fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { folder } => commands::new::run(folder),
        Commands::Whoami => commands::whoami::run(),
        Commands::Login => commands::login::run(),
        Commands::Logout => commands::logout::run(),
        Commands::Wakeup => commands::wakeup::run(),
    }
}
