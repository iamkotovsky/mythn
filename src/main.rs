mod args;
mod mythology;
mod selector;

use std::process::ExitCode;

use args::Args;
use clap::Parser;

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

    for character in characters {
        println!("{character}")
    }

    ExitCode::SUCCESS
}
