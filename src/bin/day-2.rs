use anyhow::Result;

const WAYPOINTS: &'static str = "roygbv";
const WAYPOINTS_PRIO: &'static str = "oygbvr";

fn distance(a: char, b: char) -> i32 {
    if a == b {
        return WAYPOINTS.len() as i32;
    };

    let mut diff = WAYPOINTS.find(b).unwrap() as i32 - WAYPOINTS.find(a).unwrap() as i32;

    if diff < 0 {
        diff += 6
    };

    return diff;
}

fn main() -> Result<()> {
    let mut input = aoc::fetch_input(&2)?.trim().to_string();

    input.insert(0, 'r');

    let first: i32 = input
        .chars()
        .collect::<Vec<_>>()
        .windows(2)
        .map(|x| distance(x[0], x[1]))
        .sum();

    println!("{}", first);

    input.remove(0);

    let mut second: Vec<char> = input.chars().collect();

    second.sort_by(|a, b| {
        WAYPOINTS_PRIO
            .find(b.clone())
            .unwrap()
            .cmp(&WAYPOINTS_PRIO.find(a.clone()).unwrap())
    });

    second.insert(0, 'r');

    let second: i32 = second
        .iter()
        .collect::<String>()
        .chars()
        .collect::<Vec<_>>()
        .windows(2)
        .map(|x| distance(x[0], x[1]))
        .sum();

    println!("{}", second);

    Ok(())
}
