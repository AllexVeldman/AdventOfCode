use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader, Read},
};

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
enum Elem {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

impl From<u8> for Elem {
    fn from(value: u8) -> Self {
        match value {
            b'r' => Elem::R,
            b'o' => Elem::O,
            b'y' => Elem::Y,
            b'g' => Elem::G,
            b'b' => Elem::B,
            b'v' => Elem::V,
            b'?' => Elem::Unknown,
            b => panic!("invalid input: {}", char::from(b)),
        }
    }
}

/// Check increasing length of patterns for correctness
/// If the `n`th positions are equal or '?' the pattern in `n` long.
fn solve(barcode: &[Elem]) -> usize {
    // Shortcut some edge-cases like only '?'
    let uniques: HashSet<_> = barcode.iter().collect();
    match uniques.len() {
        1 => return 1,
        2 if uniques.contains(&Elem::Unknown) => return 1,
        _ => (),
    }

    // pattern length to check
    for n in 1..barcode.len() {
        let mut ok = true;
        for start in 0..barcode.len() {
            let set: HashSet<_> = barcode[start..].iter().step_by(n).collect();

            if set.len() > 2 || (set.len() == 2 && !set.contains(&Elem::Unknown)) {
                ok = false;
                break;
            }
        }
        if ok {
            return n;
        }
    }
    barcode.len()
}

fn parse_input() -> impl Iterator<Item = Vec<Elem>> {
    let f = File::open("day4.txt").unwrap();
    BufReader::new(f)
        .lines()
        .map(|line| line.unwrap().bytes().map(Elem::from).collect())
}

fn parse_input_part2() -> impl Iterator<Item = Elem> {
    let f = File::open("day4.txt").unwrap();
    BufReader::new(f)
        .bytes()
        .filter(|b| b.as_ref().unwrap() != &b'\n')
        .map(|b| Elem::from(b.unwrap()))
}

fn main() {
    let mut price = 0;
    for line in parse_input() {
        price += solve(&line);
    }
    println!("Price: {price}");

    price = solve(&parse_input_part2().collect::<Vec<_>>());
    println!("Price Part 2: {price}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let inp = b"rgbrgbrgbr".map(|b| b.into());
        assert_eq!(solve(&inp), 3);
    }

    #[test]
    fn test_solve1() {
        let inp = b"??b?????".map(|b| b.into());
        assert_eq!(solve(&inp), 1);
    }

    #[test]
    fn test_solve2() {
        let inp = b"?rv".map(|b| b.into());
        assert_eq!(solve(&inp), 2);
    }

    #[test]
    fn test_solve3() {
        let inp = b"o??v???y".map(|b| b.into());
        assert_eq!(solve(&inp), 5);
    }
}
