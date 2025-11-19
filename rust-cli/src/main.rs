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
    New { query: String },
    Whoami,
    Login,
    Logout,
    Wakeup,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { query } => commands::new::run(query).await,
        Commands::Whoami => commands::whoami::run(),
        Commands::Login => commands::login::run(),
        Commands::Logout => commands::logout::run(),
        Commands::Wakeup => commands::wakeup::run(),
    }
}
