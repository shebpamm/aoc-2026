use std::env;

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[clap(name = "aoc-2026", version)]
pub struct Arguments {}

pub fn parse_args() -> Arguments {
    Arguments::parse()
}

fn get_session_cookie() -> Result<String> {
    Ok(env::var("AOC_SESSION_COOKIE")?)
}

pub fn fetch_input(day: i32) -> Result<String> {
    let url = format!(
        "https://adventofcode.com/2026/day/{}/input",
        day.to_string()
    );
    let cookie = get_session_cookie()?;

    let client = reqwest::blocking::Client::new();

    let res = client.get(url).header("Cookie", &cookie).send()?;

    return Ok(res.text()?);
}
