use std::{env, fs, path::Path};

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

fn fetch_input_from_api(day: &i32) -> Result<String> {
    let url = format!(
        "https://adventofcode.com/2026/day/{}/input",
        day.to_string()
    );
    let cookie = get_session_cookie()?;

    let client = reqwest::blocking::Client::new();

    let res = client.get(url).header("Cookie", &cookie).send()?;

    return Ok(res.text()?);
}

pub fn fetch_input(day: &i32) -> Result<String> {
    let path_str = format!("inputs/{}/input.txt", day.to_string());
    let path = Path::new(&path_str);

    if path.is_file() {
        return Ok(fs::read_to_string(path)?);
    }

    let input = fetch_input_from_api(&day)?;

    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, &input)?;

    Ok(input)
}
