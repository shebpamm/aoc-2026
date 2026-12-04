use anyhow::Result;

#[derive(Debug)]
enum Tile {
    Tree,
    Empty,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Tree,
            '.' => Self::Empty,
            _ => panic!("oopsie woopsie"),
        }
    }
}

type Grid = Vec<Vec<Tile>>;

fn parse_grid(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.chars().map(|c| c.into()).collect())
        .collect()
}

fn count_squares(input: &str) -> i32 {
    let grid = parse_grid(input);

    todo!()
}

fn main() -> Result<()> {
    let input = aoc::fetch_input(&3)?.trim().to_string();

    let grid = parse_grid(&input);

    println!("{:?}", grid);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn single_square() {
        const SQUARE_ONE: &'static str = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        const SQUARE_TWO: &'static str = indoc! {"
            .#..#
            .....
            .....
            .#..#
            .....
        "};
        const SQUARE_THREE: &'static str = indoc! {"
            .....
            .....
            .##..
            .##..
            .....
        "};
        const SQUARE_FOUR: &'static str = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};

        assert_eq!(count_squares(SQUARE_ONE), 1, "\n{}", SQUARE_ONE);
        assert_eq!(count_squares(SQUARE_TWO), 1, "\n{}", SQUARE_TWO);
        assert_eq!(count_squares(SQUARE_THREE), 1, "\n{}", SQUARE_THREE);
        assert_eq!(count_squares(SQUARE_FOUR), 1, "\n{}", SQUARE_FOUR);
    }

    #[test]
    fn two_squares() {
        const SQUARE_ONE: &'static str = indoc! {"
            #..#
            .##.
            .##.
            #..#
        "};
        const SQUARE_TWO: &'static str = indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "};
        const SQUARE_THREE: &'static str = indoc! {"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        "};
        const SQUARE_FOUR: &'static str = indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "};

        assert_eq!(count_squares(SQUARE_ONE), 2, "\n{}", SQUARE_ONE);
        assert_eq!(count_squares(SQUARE_TWO), 2, "\n{}", SQUARE_TWO);
        assert_eq!(count_squares(SQUARE_THREE), 2, "\n{}", SQUARE_THREE);
        assert_eq!(count_squares(SQUARE_FOUR), 2, "\n{}", SQUARE_FOUR);
    }

    #[test]
    fn five_squares() {
        const SQUARE: &'static str = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};

        assert_eq!(count_squares(SQUARE), 2, "\n{}", SQUARE);
    }

    #[test]
    fn thirty_squares() {
        const SQUARE: &'static str = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};

        assert_eq!(count_squares(SQUARE), 30, "\n{}", SQUARE);
    }
}
