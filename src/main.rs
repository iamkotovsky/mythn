mod args;
mod mythology;

use std::process::ExitCode;

use args::Args;
use clap::{Parser, ValueEnum};
use rand::seq::SliceRandom;

fn relevance(name: &str, query: &str) -> u8 {
    let name = name.to_lowercase();
    let query = query.to_lowercase();

    if name == query {
        3
    } else if name.starts_with(&query) {
        2
    } else if name.contains(&query) {
        1
    } else {
        0
    }
}

fn main() -> ExitCode {
    let args = Args::parse();

    let mut rng = rand::rng();

    let mut characters: Vec<_> = mythology::parse()
        .map(Result::unwrap)
        .filter(|c| args.pantheons.is_empty() || args.pantheons.contains(&c.pantheon))
        .filter(|c| {
            args.query
                .as_deref()
                .is_none_or(|q| c.name.to_lowercase().contains(&q.to_lowercase()))
        })
        .collect();

    if args.random {
        characters.shuffle(&mut rng);
    }

    if let Some(query) = args.query.as_ref() {
        characters.sort_unstable_by_key(|c| std::cmp::Reverse(relevance(&c.name, query)));
    }

    if let Some(limit) = args.limit {
        characters.truncate(limit);
    }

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

    return ExitCode::SUCCESS;
}
