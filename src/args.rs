use std::num::NonZeroUsize;

use clap::Parser;

use crate::mythology::Pantheon;

#[derive(Parser, Debug)]
#[command(name = "mythn", version, about = "Mythological names database")]
pub struct Args {
    /// Filter and sort by simple query string
    #[arg(long, short)]
    pub query: Option<Box<str>>,

    /// Filter by pantheon
    #[arg(long, short, value_enum, num_args = 1..)]
    pub pantheons: Vec<Pantheon>,

    /// Adds randomness to answer
    #[arg(long, short)]
    pub random: bool,

    /// Maximum number of results
    #[arg(long, short)]
    pub limit: Option<NonZeroUsize>,
}
