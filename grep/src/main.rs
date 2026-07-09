use clap::Parser;
use anyhow::{Context, Result};
use predicates::reflection::PredicateReflection;
use std::{thread, time::Duration};

#[derive(Parser)]
struct Cli {
    path: std::path::PathBuf,
    pattern: String,
}

// #[derive(Debug)]
// struct CustomError(String);

fn main() -> Result<()>{
    let args = Cli::parse();
    let content = std::fs::read_to_string(&args.path)
        .with_context(|| format!("could not read file `{}`", args.path.display()))?;
    grep::find_matches(&content, &args.pattern, &mut std::io::stdout());
    Ok(())
}