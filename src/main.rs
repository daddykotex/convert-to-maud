use clap::Parser;
use std::path::PathBuf;
use anyhow::Result;

/// Options for the CLI
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to a directory with HTML files
    #[arg(short, long)]
    path: PathBuf,
}


/// This projects aims to be a simple experimentation project for me.
/// I don't recommend using that in production, but do whatever you want.
/// 
/// Runs a program that recursively traverse a directory to transform any `html`
/// file it finds and transforms it into a maud template.
#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("Running on {}", args.path.display());

    Ok(())
}
