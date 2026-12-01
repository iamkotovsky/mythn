mod args;
mod mythology;
mod selector;

use std::process::ExitCode;

use args::Args;
use clap::{Parser, ValueEnum};

fn main() -> ExitCode {
    let args = Args::parse();

    let characters = selector::select(
        args.query.as_deref(),
        &args.pantheons,
        args.limit,
        args.random,
    );

    if characters.is_empty() {
        return ExitCode::FAILURE;
    }

    println!("{}", characters.len());

    for c in characters {
        println!(
            "{} - {} ({}) {:?}",
            c.name,
            c.title,
            c.pantheon.to_possible_value().unwrap().get_name(),
            c.alts
        )
    }

    ExitCode::SUCCESS
}
