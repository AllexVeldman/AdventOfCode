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

use Plot::Tree;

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
        // find the first left Tree
        for (idx, plot) in self.0[0].iter().enumerate() {
            match plot {
                Plot::Tree => {
                    return IterForest {
                        forest: self,
                        left: Coordinate { x: idx, y: 0 },
                        right: None,
                    };
                }
                Plot::Empty => continue,
            }
        }
        IterForest {
            forest: self,
            left: Coordinate { x: 0, y: 0 },
            right: Some(Coordinate {
                x: self.0[0].len() - 1,
                y: 0,
            }),
        }
    }
}

struct IterForest<'a> {
    forest: &'a Forest,
    left: Coordinate,
    right: Option<Coordinate>,
}

impl Iterator for IterForest<'_> {
    type Item = (Coordinate, Coordinate);

    fn next(&mut self) -> Option<Self::Item> {
        let max_width = self.forest.0[self.left.y].len() - 1;
        // println!("{:?}:{:?}", self.left, self.right);
        // sleep(Duration::from_secs(1));
        // First see which pointer we are progressing
        match self.right {
            None => {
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
                // We reached the end of the row, which means there is nothing on this row
                // for either left or right, put both pointers on the last element so we advance to the
                // next row
                self.left = Coordinate {
                    x: max_width,
                    y: self.left.y,
                };
                self.right = Some(Coordinate {
                    x: max_width,
                    y: self.left.y,
                });
                self.next()
            }
            Some(right) if right.x < max_width => {
                // There is already a right and it's not at the end of the row, we can progress right
                for (idx, plot) in self.forest.0[self.left.y][right.x + 1..].iter().enumerate() {
                    match plot {
                        Plot::Tree => {
                            // We found a Tree on the same row, update the right pointer and return
                            self.right = Some(Coordinate {
                                x: right.x + 1 + idx,
                                y: self.left.y,
                            });
                            return Some((self.left, self.right.unwrap()));
                        }
                        Plot::Empty => continue,
                    }
                }
                // We reached the end of the row with right, which means we can progress left
                self.right = Some(Coordinate {
                    x: max_width,
                    y: self.left.y,
                });
                self.next()
            }
            Some(_) if self.left.x < max_width => {
                // right is at the end of the row, left is not, progress left
                self.right = None;
                for (idx, plot) in self.forest.0[self.left.y][self.left.x + 1..]
                    .iter()
                    .enumerate()
                {
                    match plot {
                        Plot::Tree => {
                            self.left.x = self.left.x + 1 + idx;
                            return self.next();
                        }
                        Plot::Empty => continue,
                    }
                }
                // End of the row, we can continue to the next
                self.left = Coordinate {
                    x: max_width,
                    y: self.left.y,
                };
                self.right = Some(Coordinate {
                    x: max_width,
                    y: self.left.y,
                });
                self.next()
            }
            _ => {
                // Both left and right are at the end of the row, progress to the next row
                self.left.y += 1;
                if self.left.y >= self.forest.0.len() {
                    // we have handled the last row, stop iteration
                    return None;
                }
                for (idx, plot) in self.forest.0[self.left.y].iter().enumerate() {
                    match plot {
                        Plot::Tree => {
                            self.right = None;
                            self.left.x = idx;
                            return self.next();
                        }
                        Plot::Empty => continue,
                    }
                }
                // empty row, progress to the next
                self.left = Coordinate {
                    x: max_width,
                    y: self.left.y,
                };
                self.right = Some(Coordinate {
                    x: max_width,
                    y: self.left.y,
                });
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
    /// Return the horizontal distance between self and other
    fn distance(&self, other: Coordinate) -> usize {
        other.x - self.x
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
    let distance = left.distance(right);
    matches!(
        (forest.plot(left + distance), forest.plot(right + distance)),
        (Plot::Tree, Plot::Tree)
    )
}

fn main() {
    let forest = parse_input(read_file());
    //     let inp = r#"#####
    // #####
    // #####
    // #####
    // #####"#
    //         .bytes()
    //         .map(|b| b.into());
    //     let forest = parse_input(inp);

    let max_y = forest.0.len() - 1;

    let mut count = 0;
    for (left, right) in forest.iter() {
        let distance = left.distance(right);
        if left.y + distance > max_y {
            continue;
        }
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
