use anyhow::Result;

fn main() -> Result<()> {
    let args = aoc::parse_args();

    println!("{:#?}", args);

    let input = aoc::fetch_input(&1)?;

    println!("{}", input);

    Ok(())
}
