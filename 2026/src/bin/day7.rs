use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    thread::sleep,
    time::Duration,
};

/// Resolved coordinate
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Coo([isize; 2]);

impl From<&str> for Coo {
    fn from(value: &str) -> Self {
        // parse "is at x,y"
        let (lhs, rhs) = value
            .strip_prefix("is at ")
            .unwrap()
            .split_once(',')
            .expect("Valid coordinates");
        Coo([lhs.parse::<isize>().unwrap(), rhs.parse::<isize>().unwrap()])
    }
}

enum Resolve {
    Resolved(Coo),
    Needs(Vec<String>),
}

/// Instruction relative to a resolved coordinate
#[derive(Debug, PartialEq, Eq)]
enum Inst {
    DistFrom {
        offset: [isize; 2],
        from: String,
    },
    Between {
        lhs: String,
        rhs: String,
        // target is 1/fraction between lhs and rhs, starting from lhs
        // by default this is 2, so halve-way between them.
        // When two `Between` are chained, this is 3, so a third of the way.
        fraction: usize,
    },
    /// node is `source` mirrored over `mirror`
    Mirrored {
        source: String,
        mirror: String,
    },
}

impl From<&str> for Inst {
    fn from(value: &str) -> Self {
        match value {
            line if line.starts_with("is between") => parse_between(line),
            line if line.starts_with("is") => parse_dist_from(line),
            line => panic!("Invalid line: '{line}'"),
        }
    }
}

impl Inst {
    fn resolve(&self, treasure_map: &HashMap<String, Node>) -> Resolve {
        match self {
            Inst::Between { lhs, rhs, fraction } => match (
                treasure_map.get(lhs).unwrap(),
                treasure_map.get(rhs).unwrap(),
            ) {
                (Node::Resolved(lhs), Node::Resolved(rhs)) => {
                    let diff_0 = (lhs.0[0] - rhs.0[0]) / *fraction as isize;
                    let diff_1 = (lhs.0[1] - rhs.0[1]) / *fraction as isize;
                    let coo = Coo([rhs.0[0] + diff_0, rhs.0[1] + diff_1]);
                    Resolve::Resolved(coo)
                }
                (Node::Relative(_), Node::Relative(_)) => {
                    Resolve::Needs(vec![lhs.to_string(), rhs.to_string()])
                }
                (Node::Relative(_), _) => Resolve::Needs(vec![lhs.to_string()]),
                (_, Node::Relative(_)) => Resolve::Needs(vec![rhs.to_string()]),
            },
            Inst::DistFrom { offset, from } => match treasure_map[from] {
                Node::Resolved(from) => {
                    let coo = Coo([from.0[0] + offset[0], from.0[1] + offset[1]]);
                    Resolve::Resolved(coo)
                }
                _ => Resolve::Needs(vec![from.to_string()]),
            },
            Inst::Mirrored { source, mirror } => match (
                treasure_map.get(source).unwrap(),
                treasure_map.get(mirror).unwrap(),
            ) {
                (Node::Resolved(source), Node::Resolved(mirror)) => {
                    let coo = Coo([
                        mirror.0[0] + (mirror.0[0] - source.0[0]),
                        mirror.0[1] + (mirror.0[1] - source.0[1]),
                    ]);
                    Resolve::Resolved(coo)
                }
                (Node::Relative(_), Node::Relative(_)) => {
                    Resolve::Needs(vec![source.to_string(), mirror.to_string()])
                }
                (Node::Relative(_), _) => Resolve::Needs(vec![source.to_string()]),
                (_, Node::Relative(_)) => Resolve::Needs(vec![mirror.to_string()]),
            },
        }
    }

    /// Invert the instruction relative to the input key
    fn inverse(&self, key: &str) -> Vec<(String, Inst)> {
        match self {
            Inst::DistFrom { offset, from } => vec![(
                from.clone(),
                Inst::DistFrom {
                    offset: [-offset[0], -offset[1]],
                    from: key.to_string(),
                },
            )],
            Inst::Between { lhs, rhs, fraction } if *fraction == 2 => vec![
                (
                    lhs.to_string(),
                    Inst::Mirrored {
                        source: rhs.to_string(),
                        mirror: key.to_string(),
                    },
                ),
                (
                    rhs.to_string(),
                    Inst::Mirrored {
                        source: lhs.to_string(),
                        mirror: key.to_string(),
                    },
                ),
            ],
            _ => panic!("Input does not contain mirrored lines"),
        }
    }

    /// Try to combine two instructions into a single
    ///
    /// - Two Between with 2 overlapping keys -> single between with fraction=3
    ///   `A -> B -> C -> D`:
    ///   `<key> between A and C + C between B and D` == `<key> at 1/3 between A and D`
    ///
    /// Might not need this one:
    /// - Two offset with a shared key -> single offset
    ///   `<key> is +10,-3 from B` + `B is -3,+5 from C` == `<key> is +7,+2 from C`
    fn combine(&self, key: &str, treasure_map: &HashMap<String, Node>) -> Option<Inst> {
        if let Inst::Between { lhs, rhs, fraction } = self {
            // see if we have a rhs = Between{<key>, ..}
            if let Node::Relative(insts) = &treasure_map[rhs] {
                for inst in insts {
                    match inst {
                        Inst::Between {
                            lhs: lhs2,
                            rhs: rhs2,
                            fraction: fraction2,
                        } if lhs2 == key => {
                            println!("found combinable Between");
                            return Some(Inst::Between {
                                lhs: lhs.to_string(),
                                rhs: rhs2.to_string(),
                                fraction: fraction + 1,
                            });
                        }
                        _ => (),
                    }
                }
                None
            } else {
                None
            }
        } else {
            None
        }
    }
}

/// parse "is between A and B"
fn parse_between(value: &str) -> Inst {
    let (lhs, rhs) = value
        .strip_prefix("is between ")
        .unwrap()
        .split_once(" and ")
        .expect("Valid nodes");
    Inst::Between {
        lhs: lhs.to_string(),
        rhs: rhs.to_string(),
        fraction: 2,
    }
}

/// parse "is x,y from A"
fn parse_dist_from(value: &str) -> Inst {
    let (offset, from) = value
        .strip_prefix("is ")
        .unwrap()
        .split_once(" from ")
        .expect("Valid instruction");
    let (lhs, rhs) = offset.split_once(',').expect("valid offset");
    Inst::DistFrom {
        offset: [lhs.parse::<isize>().unwrap(), rhs.parse::<isize>().unwrap()],
        from: from.to_string(),
    }
}

/// A specific node, can be a resolved coordinate or relative to other coordinates
#[derive(Debug, PartialEq, Eq)]
enum Node {
    Resolved(Coo),
    Relative(Vec<Inst>),
}

impl From<&str> for Node {
    fn from(value: &str) -> Self {
        match value {
            line if line.starts_with("is at") => Node::Resolved(line.into()),
            line => Node::Relative(vec![line.into()]),
        }
    }
}

fn read_file() -> impl Iterator<Item = String> {
    let f = File::open("day7.txt").unwrap();
    BufReader::new(f).lines().map(|line| line.unwrap())
}

fn parse(input: impl Iterator<Item = String>) -> HashMap<String, Node> {
    let mut result = HashMap::new();
    for line in input {
        for (key, mut node) in parse_line(&line) {
            match node {
                Node::Resolved(_) => {
                    result.insert(key, node);
                }
                Node::Relative(ref mut insts) => {
                    match result.get_mut(&key) {
                        None => {
                            result.insert(key, node);
                        }
                        Some(Node::Resolved(_)) => (),
                        Some(Node::Relative(existing_insts)) => {
                            existing_insts.append(insts);
                        }
                    };
                }
            };
        }
    }
    result
}

fn parse_line(line: &str) -> Vec<(String, Node)> {
    // Parse the forward definition "A <rest>"
    let (key, rest) = match line.split_once(' ') {
        Some((key, rest)) => (key, rest),
        _ => panic!("No key in line: {line:?}"),
    };
    let node = match rest {
        line if line.starts_with("is at") => Node::Resolved(line.into()),
        line => Node::Relative(vec![line.into()]),
    };
    if let Node::Relative(insts) = &node {
        let mut results = Vec::new();
        for inst in insts.iter() {
            for (inv_key, inst) in inst.inverse(key) {
                results.push((inv_key, Node::Relative(vec![inst])));
            }
        }
        results.push((key.to_string(), node));
        results
    } else {
        vec![(key.to_string(), node)]
    }
}

fn find_treasure(treasure_map: &mut HashMap<String, Node>, start: &str) -> Coo {
    let mut queue = VecDeque::from([start.to_string()]);

    while let Some(node) = queue.pop_front() {
        // print!("{node}\r");
        // sleep(Duration::from_millis(50));
        match &treasure_map[&node] {
            Node::Resolved(_) => continue,
            Node::Relative(insts) => {
                let mut coo = None;
                let mut needs = Vec::new();
                for inst in insts {
                    match inst.resolve(treasure_map) {
                        Resolve::Resolved(res) => {
                            coo = Some(res);
                            break;
                        }
                        Resolve::Needs(items) => {
                            needs.extend(items);
                        }
                    }
                    if let Some(inst) = inst.combine(&node, treasure_map) {
                        match inst.resolve(treasure_map) {
                            Resolve::Resolved(res) => {
                                coo = Some(res);
                                break;
                            }
                            Resolve::Needs(items) => {
                                needs.extend(items);
                            }
                        }
                    };
                }
                if let Some(coo) = coo {
                    if node == start {
                        return coo;
                    }
                    treasure_map.insert(node, Node::Resolved(coo));
                } else {
                    if !queue.contains(&node) {
                        queue.push_back(node);
                    }
                    for n in needs {
                        if !queue.contains(&n) {
                            queue.push_front(n);
                        }
                    }
                }
            }
        };
    }
    match treasure_map[start] {
        Node::Resolved(coo) => coo,
        _ => panic!("Did not resolve {start}"),
    }
}

fn part1() -> Coo {
    //     let mut treasure_map = parse(
    //         r#"A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B"#
    //             .split_terminator('\n')
    //             .map(|line| line.to_string()),
    //     );
    let mut treasure_map = parse(read_file());
    println!("Parsed");

    let coo = find_treasure(&mut treasure_map, "SHOVEL");
    println!("SHOVEL: {coo:?}");
    coo
}

fn part2() {
    // HF is between WQGKGN and X
    // find X
    // there is no linear path to from a defined coordinate to X
    // this probably needs inferring a location from multiple relative locations

    let mut treasure_map = parse(read_file());
    let coo = find_treasure(&mut treasure_map, "X");
    println!("X: {coo:?}");
}

fn main() {
    part1();
    // part2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(), Coo([11800, 11207]));
    }
}
