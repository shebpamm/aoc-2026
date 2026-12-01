use clap::{Parser};

#[derive(Debug, Parser)]
#[clap(name = "aoc-2026", version)]
pub struct Arguments {}

pub fn parse_args() -> Arguments {
    Arguments::parse()
}
