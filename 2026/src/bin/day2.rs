use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
enum WayPoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl TryFrom<char> for WayPoint {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err("Invalid waypoint"),
        }
    }
}

fn distances() -> HashMap<(char, char), usize> {
    let mut result = HashMap::new();
    for (from_idx, from) in PATTERN.into_iter().enumerate() {
        for (to_idx, to) in PATTERN.into_iter().enumerate() {
            if to_idx <= from_idx {
                result.insert((from, to), PATTERN.len() - from_idx + to_idx);
            } else {
                result.insert((from, to), to_idx - from_idx);
            }
        }
    }
    result
}

fn total_dist(waypoints: impl Iterator<Item = char>) -> usize {
    let dists = distances();
    let mut from: char = 'r';
    let mut dist = 0_usize;
    for to in waypoints {
        let to: char = to;
        if to == '\n' {
            break;
        }
        dist += dists
            .get(&(from, to))
            .unwrap_or_else(|| panic!("{:?}", (from, to)));
        from = to;
    }
    dist
}

fn bucket(waypoints: impl Iterator<Item = char>) -> HashMap<char, usize> {
    let mut result = HashMap::new();

    for wp in waypoints {
        if wp == '\n' {
            continue;
        }
        *result.entry(wp).or_default() += 1;
    }

    result
}

struct Rearanged {
    buckets: HashMap<char, usize>,
    current: WayPoint,
}

impl Rearanged {
    fn new(waypoints: impl Iterator<Item = char>) -> Self {
        Self {
            buckets: bucket(waypoints),
            current: WayPoint::R,
        }
    }

    fn get_next(&mut self, order: impl Iterator<Item = char>) -> char {
        for char in order {
            if let Some(count) = self.buckets.get_mut(&char) {
                *count -= 1;
                if *count == 0 {
                    self.buckets.remove(&char);
                }
                return char;
            }
        }
        panic!("Not found in {:?}", self.buckets)
    }
}

impl Iterator for Rearanged {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        if self.buckets.is_empty() {
            return None;
        }
        match self.current {
            WayPoint::R => Some(self.get_next("rvbgyo".chars())),
            WayPoint::O => Some(self.get_next("orvbgy".chars())),
            WayPoint::Y => Some(self.get_next("yorvbg".chars())),
            WayPoint::G => Some(self.get_next("gyorvb".chars())),
            WayPoint::B => Some(self.get_next("bgyorv".chars())),
            WayPoint::V => Some(self.get_next("vbgyor".chars())),
        }
    }
}

fn read_file() -> impl Iterator<Item = char> {
    let f = File::open("day2.txt").unwrap();
    let reader = BufReader::new(f);
    reader.bytes().map(|v| v.unwrap().into())
}

fn main() {
    println!("First: {}", total_dist(read_file()));
    println!("Second: {}", total_dist(Rearanged::new(read_file())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dist() {
        assert_eq!(distances()[&('y', 'b')], 2);
        assert_eq!(distances()[&('g', 'o')], 4);
        assert_eq!(distances()[&('r', 'r')], 6);
    }

    #[test]
    fn test_day2() {
        assert_eq!(total_dist("roygbv".chars()), 11);
        assert_eq!(total_dist("vbgyor".chars()), 30);
        assert_eq!(total_dist("vvvvvv".chars()), 35);
    }
}
