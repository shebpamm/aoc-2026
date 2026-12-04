use std::ops::{Index, RangeFrom};

use anyhow::Result;

#[derive(Debug)]
enum TileKind {
    Tree,
    Empty,
}

impl From<char> for TileKind {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Tree,
            '.' => Self::Empty,
            _ => panic!("oopsie woopsie"),
        }
    }
}

#[derive(Debug)]
struct Tile {
    x: usize,
    y: usize,
    kind: TileKind,
}

impl Tile {
    fn new(x: usize, y: usize, kind: TileKind) -> Self {
        Self { x, y, kind }
    }
}

#[derive(Debug)]
struct Grid {
    size: usize,
    tiles: Vec<Tile>,
}

impl From<&str> for Grid {
    fn from(input: &str) -> Self {
        let n = input.lines().next().unwrap().len();

        let mut idx = 0;
        let tiles: Vec<Tile> = input
            .chars()
            .filter(|c| c == &'#' || c == &'.')
            .map(|c| {
                // a bit evil to use side effects, but i'd rather use map than a for loop..
                let i = idx.clone();
                idx += 1;

                Tile::new(i % n, (i - (i % n)) / n, c.into())
            })
            .collect();

        Self { size: n, tiles }
    }
}

impl Grid {
    fn trees(&self) -> impl Iterator<Item = &Tile> {
        self.tiles
            .iter()
            .filter(|t| matches!(t.kind, TileKind::Tree))
    }

    fn section(&self, y: RangeFrom<usize>, x: RangeFrom<usize>) -> Vec<&Tile> {
        self.tiles
            .chunks(self.size)
            .skip(y.start)
            .flat_map(|row| row[x.clone()].iter())
            .collect()
    }
}

impl Index<usize> for Grid {
    type Output = [Tile];
    fn index(&self, y: usize) -> &Self::Output {
        let n = self.size as usize;
        &self.tiles[y * n..y * n + n]
    }
}

fn count_squares(input: &str) -> i32 {
    let grid: Grid = input.into();
    let mut count = 0;

    for tree in grid.trees() {
        if tree.x == grid.size {
            continue;
        };

        let top_right_corner_candidates: Vec<&Tile> = grid[tree.y][tree.x + 1..]
            .iter()
            .filter(|t| matches!(t.kind, TileKind::Tree))
            .collect();

        for corner in top_right_corner_candidates {
            let distance = corner.x - tree.x;

            if tree.y + distance >= grid.size {
                continue;
            };

            if let TileKind::Tree = grid[tree.y + distance][tree.x].kind
                && let TileKind::Tree = grid[corner.y + distance][corner.x].kind
            {
                count += 1;
            }
        }
    }

    count
}

fn count_any_squares(input: &str) -> i32 {
    let grid: Grid = input.into();
    let mut count = count_squares(input);

    for tree in grid.trees() {
        let top_right_corner_candidates: Vec<&Tile> = grid
            .section(tree.y + 1.., tree.x + 1..)
            .into_iter()
            .filter(|t| matches!(t.kind, TileKind::Tree))
            .collect();

        for corner in &top_right_corner_candidates {
            let relative_corner_y = corner.y as i32 - tree.y as i32;
            let relative_corner_x = corner.x as i32 - tree.x as i32;

            let bottom_left_x: i32 = tree.x as i32 - relative_corner_y;
            let bottom_left_y: i32 = tree.y as i32 + relative_corner_x;

            if bottom_left_y < 0
                || bottom_left_x < 0
                || bottom_left_y >= grid.size as i32
                || bottom_left_x >= grid.size as i32
            {
                continue;
            };

            let bottom_left = &grid[bottom_left_y as usize][bottom_left_x as usize];

            let bottom_right_x = corner.x as i32 - relative_corner_y;
            let bottom_right_y = corner.y as i32 + relative_corner_x;

            if bottom_right_y < 0
                || bottom_right_x < 0
                || bottom_right_y >= grid.size as i32
                || bottom_right_x >= grid.size as i32
            {
                continue;
            };

            let bottom_right = &grid[bottom_right_y as usize][bottom_right_x as usize];

            match (&bottom_left.kind, &bottom_right.kind) {
                (TileKind::Tree, TileKind::Tree) => {
                    count += 1;
                }
                (_, _) => {}
            };
        }
    }

    count
}

fn main() -> Result<()> {
    let input = aoc::fetch_input(&3)?.trim().to_string();

    let first = count_squares(&input);

    println!("{}", first);

    let second = count_any_squares(&input);

    println!("{}", second);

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

        assert_eq!(count_squares(SQUARE), 5, "\n{}", SQUARE);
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

    // chapter 2 tests
    #[test]
    fn single_any_square() {
        const SQUARE_ONE: &'static str = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        const SQUARE_TWO: &'static str = indoc! {"
            .#...
            ....#
            .....
            #....
            ...#.
        "};
        const SQUARE_THREE: &'static str = indoc! {"
            ..#..
            .....
            #...#
            .....
            ..#..
        "};
        const SQUARE_FOUR: &'static str = indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "};

        assert_eq!(count_any_squares(SQUARE_ONE), 1, "\n{}", SQUARE_ONE);
        assert_eq!(count_any_squares(SQUARE_TWO), 1, "\n{}", SQUARE_TWO);
        assert_eq!(count_any_squares(SQUARE_THREE), 1, "\n{}", SQUARE_THREE);
        assert_eq!(count_any_squares(SQUARE_FOUR), 1, "\n{}", SQUARE_FOUR);
    }

    #[test]
    fn five_any_squares() {
        const SQUARE_ONE: &'static str = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};

        assert_eq!(count_any_squares(SQUARE_ONE), 5, "\n{}", SQUARE_ONE);
    }

    #[test]
    fn six_any_squares() {
        const SQUARE_ONE: &'static str = indoc! {"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        "};
        const SQUARE_TWO: &'static str = indoc! {"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        "};

        assert_eq!(count_any_squares(SQUARE_ONE), 6, "\n{}", SQUARE_ONE);
        assert_eq!(count_any_squares(SQUARE_TWO), 6, "\n{}", SQUARE_TWO);
    }

    #[test]
    fn ton_of_any_squares() {
        const SQUARE_ONE: &'static str = indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};

        assert_eq!(count_any_squares(SQUARE_ONE), 196, "\n{}", SQUARE_ONE);
    }
}
