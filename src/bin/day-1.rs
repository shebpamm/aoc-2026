use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    let args = aoc::parse_args();

    println!("{:#?}", args);

    let input = aoc::fetch_input(&1)?;

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for id in input.lines() {
        *counts.entry(id.parse::<i32>().unwrap()).or_insert(0) += 1
    }

    let mut ordered: Vec<(&i32, &i32)> = counts.iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(a.1));

    let first: i32 = ordered
        .first_chunk::<3>()
        .unwrap()
        .iter()
        .map(|x| x.0)
        .product();
    println!("{}", first);

    let second: i32 = ordered
        .last_chunk::<3>()
        .unwrap()
        .iter()
        .map(|x| x.0)
        .product();
    println!("{}", second);

    Ok(())
}
