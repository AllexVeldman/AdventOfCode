use std::{
    fs::File,
    io::{BufReader, Read},
    ops::Add,
    thread::sleep,
    time::Duration,
};

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Plot {
    Tree,
    Empty,
}

use Plot::Empty;

impl From<char> for Plot {
    fn from(value: char) -> Self {
        match value {
            '.' => Plot::Empty,
            '#' => Plot::Tree,
            err => panic!("Invalid input: {err:?}"),
        }
    }
}

#[derive(Debug)]
struct Forest(Vec<Vec<Plot>>);

impl Forest {
    fn plot(&self, co: Coordinate) -> Plot {
        self.0[co.y][co.x]
    }

    /// Iterator over all horizontal coordinate pairs
    fn iter(&self) -> IterForest {
        IterForest {
            forest: self,
            left: Coordinate { x: 0, y: 0 },
            right: None,
            progress_left: true,
        }
    }
}

struct IterForest<'a> {
    forest: &'a Forest,
    left: Coordinate,
    right: Option<Coordinate>,
    progress_left: bool,
}

impl Iterator for IterForest<'_> {
    type Item = (Coordinate, Coordinate);

    fn next(&mut self) -> Option<Self::Item> {
        let max_height = self.forest.0.len() - 1;

        // println!("{}: {:?}:{:?}", self.progress_left, self.left, self.right);
        // sleep(Duration::from_secs(1));
        // First see which pointer we are progressing
        match (self.progress_left, self.right) {
            (true, _) => {
                // progress left
                self.right = None;
                for (idx, plot) in self.forest.0[self.left.y][self.left.x..].iter().enumerate() {
                    match plot {
                        Plot::Tree => {
                            // found a new left
                            self.progress_left = false;
                            self.left.x += idx;
                            return self.next();
                        }
                        Plot::Empty => continue,
                    }
                }
                // End of the row, we can continue to the next
                if self.left.y + 1 > max_height {
                    // End of the forest
                    return None;
                }
                self.left = Coordinate {
                    x: 0,
                    y: self.left.y + 1,
                };
                self.next()
            }
            (false, None) => {
                // we only have a left, find the first right
                for (idx, plot) in self.forest.0[self.left.y][self.left.x + 1..]
                    .iter()
                    .enumerate()
                {
                    match plot {
                        Plot::Tree => {
                            // We found a Tree on the same row, update the right pointer and return
                            self.right = Some(Coordinate {
                                x: self.left.x + 1 + idx,
                                y: self.left.y,
                            });
                            // Yield the pair
                            return Some((self.left, self.right.unwrap()));
                        }
                        Plot::Empty => continue,
                    }
                }
                // We reached the end of the row, right should continue on the next row
                if self.left.y + 1 > max_height {
                    // End of the forest
                    return None;
                } else {
                    self.right = Some(Coordinate {
                        // this skips the plot straight down
                        x: self.left.x,
                        y: self.left.y + 1,
                    });
                }
                self.next()
            }
            (false, Some(right)) => {
                // There is already a right we should progress
                for (idx, plot) in self.forest.0[right.y][right.x + 1..].iter().enumerate() {
                    match plot {
                        Plot::Tree => {
                            // We found a Tree on the same row, update the right pointer and return
                            self.right = Some(Coordinate {
                                x: right.x + 1 + idx,
                                y: right.y,
                            });
                            // Yield the pair
                            return Some((self.left, self.right.unwrap()));
                        }
                        Plot::Empty => continue,
                    }
                }
                // We reached the end of the row with right, progress to the next row
                if right.y + 1 > max_height {
                    // End of the forste for right, progress left
                    self.progress_left = true;
                    self.left.x += 1;
                    self.right = None;
                } else {
                    self.right = Some(Coordinate {
                        x: self.left.x,
                        y: right.y + 1,
                    });
                }
                self.next()
            }
        }
    }
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
struct Coordinate {
    y: usize,
    x: usize,
}

impl Coordinate {
    /// Return the coordinates for the two plots to check
    fn distance(&self, other: Coordinate) -> Option<(Coordinate, Coordinate)> {
        // self: top left
        // other: top right
        let x_offset = other.x - self.x;
        let y_offset = other.y - self.y;
        if self.x >= y_offset && other.x >= y_offset {
            Some((
                // bottom left
                Coordinate {
                    x: self.x - y_offset,
                    y: self.y + x_offset,
                },
                // bottom right
                Coordinate {
                    x: other.x - y_offset,
                    y: other.y + x_offset,
                },
            ))
        } else {
            None
        }
    }
}

impl From<(usize, usize)> for Coordinate {
    fn from(value: (usize, usize)) -> Self {
        Self {
            x: value.0,
            y: value.1,
        }
    }
}

impl Add<usize> for Coordinate {
    type Output = Coordinate;

    fn add(self, rhs: usize) -> Self::Output {
        Coordinate {
            x: self.x,
            y: self.y + rhs,
        }
    }
}

fn parse_input(input: impl Iterator<Item = char>) -> Forest {
    let mut matrix = Vec::new();
    let mut row = Vec::new();
    for byte in input {
        if byte == '\n' {
            matrix.push(row);
            row = Vec::new();
        } else {
            row.push(byte.into())
        }
    }
    if !row.is_empty() {
        matrix.push(row);
    }
    Forest(matrix)
}

fn read_file() -> impl Iterator<Item = char> {
    let f = File::open("day3.txt").unwrap();
    BufReader::new(f).bytes().map(|b| b.unwrap().into())
}

fn check_for_square(forest: &Forest, left: Coordinate, right: Coordinate) -> bool {
    // expect a Tree at this distance vertically of both coordinates
    let max_y = forest.0.len() - 1;
    if let Some((bot_left, bot_right)) = left.distance(right) {
        // println!("Bottom: {:?}:{:?}", bot_left, bot_right);
        if bot_left.y > max_y || bot_right.y > max_y {
            return false;
        }
        matches!(
            (forest.plot(bot_left), forest.plot(bot_right)),
            (Plot::Tree, Plot::Tree)
        )
    } else {
        false
    }
}

fn main() {
    let forest = parse_input(read_file());
    //     let inp = r#"#######
    // #######
    // #######
    // #######
    // #######
    // #######
    // #######"#
    //         .bytes()
    //         .map(|b| b.into());
    //     let forest = parse_input(inp);

    let mut count = 0;
    for (left, right) in forest.iter() {
        // println!("Yield: {:?}:{:?}", left, right);
        if check_for_square(&forest, left, right) {
            count += 1;
        }
    }
    println!("squares: {count}");
}

#[cfg(test)]
mod tests {
    use super::Plot::{Empty, Tree};
    use super::*;

    #[test]
    fn test_parse_input() {
        let inp = r#"#...#
.....
.....
.....
#...#"#
            .bytes()
            .map(|b| b.into());
        let forest = parse_input(inp);
        assert_eq!(
            forest.0,
            [
                [Tree, Empty, Empty, Empty, Tree],
                [Empty, Empty, Empty, Empty, Empty],
                [Empty, Empty, Empty, Empty, Empty],
                [Empty, Empty, Empty, Empty, Empty],
                [Tree, Empty, Empty, Empty, Tree]
            ]
        );

        let rest = forest.iter().collect::<Vec<_>>();
        assert_eq!(
            rest,
            [
                (Coordinate { x: 0, y: 0 }, Coordinate { x: 4, y: 0 }),
                (Coordinate { x: 0, y: 4 }, Coordinate { x: 4, y: 4 })
            ]
        );
    }

    #[test]
    fn test_forest_iter() {
        let inp = r#"#.###
.##.#
##.##
.#.#.
.##.#"#
            .bytes()
            .map(|b| b.into());
        let forest = parse_input(inp);

        let rest = forest.iter().collect::<Vec<_>>();
        assert_eq!(
            rest,
            [
                (Coordinate { y: 0, x: 0 }, Coordinate { y: 0, x: 2 }),
                (Coordinate { y: 0, x: 0 }, Coordinate { y: 0, x: 3 }),
                (Coordinate { y: 0, x: 0 }, Coordinate { y: 0, x: 4 }),
                (Coordinate { y: 0, x: 2 }, Coordinate { y: 0, x: 3 }),
                (Coordinate { y: 0, x: 2 }, Coordinate { y: 0, x: 4 }),
                (Coordinate { y: 0, x: 3 }, Coordinate { y: 0, x: 4 }),
                (Coordinate { y: 1, x: 1 }, Coordinate { y: 1, x: 2 }),
                (Coordinate { y: 1, x: 1 }, Coordinate { y: 1, x: 4 }),
                (Coordinate { y: 1, x: 2 }, Coordinate { y: 1, x: 4 }),
                (Coordinate { y: 2, x: 0 }, Coordinate { y: 2, x: 1 }),
                (Coordinate { y: 2, x: 0 }, Coordinate { y: 2, x: 3 }),
                (Coordinate { y: 2, x: 0 }, Coordinate { y: 2, x: 4 }),
                (Coordinate { y: 2, x: 1 }, Coordinate { y: 2, x: 3 }),
                (Coordinate { y: 2, x: 1 }, Coordinate { y: 2, x: 4 }),
                (Coordinate { y: 2, x: 3 }, Coordinate { y: 2, x: 4 }),
                (Coordinate { y: 3, x: 1 }, Coordinate { y: 3, x: 3 }),
                (Coordinate { y: 4, x: 1 }, Coordinate { y: 4, x: 2 }),
                (Coordinate { y: 4, x: 1 }, Coordinate { y: 4, x: 4 }),
                (Coordinate { y: 4, x: 2 }, Coordinate { y: 4, x: 4 })
            ]
        );
    }
}
