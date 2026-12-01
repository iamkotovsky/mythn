use std::num::NonZeroUsize;

use crate::mythology::{Character, Pantheon};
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

pub fn select(
    query: Option<&str>,
    pantheons: &[Pantheon],
    limit: Option<NonZeroUsize>,
    random: bool,
) -> Box<[Character]> {
    let mut rng = rand::rng();

    let mut characters: Vec<_> = crate::mythology::parse()
        .filter_map(Result::ok)
        .filter(|c| pantheons.is_empty() || pantheons.contains(&c.pantheon))
        .filter(|c| {
            query.is_none_or(|q| {
                let q = q.to_lowercase();

                c.name.to_lowercase().contains(&q)
                    || c.alts
                        .iter()
                        .map(Box::as_ref)
                        .any(|name| name.to_lowercase().contains(&q))
            })
        })
        .collect();

    if random {
        characters.shuffle(&mut rng);
    }

    if let Some(query) = query {
        characters.sort_unstable_by_key(|c| std::cmp::Reverse(relevance(&c.name, query)));
    }

    if let Some(limit) = limit {
        characters.truncate(limit.into());
    }

    characters.into_boxed_slice()
}
