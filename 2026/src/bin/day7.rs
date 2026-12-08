use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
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

/// Instruction relative to a resolved coordinate
#[derive(Debug, PartialEq, Eq)]
enum Inst {
    DistFrom { offset: [isize; 2], from: String },
    Between([String; 2]),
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
    fn resolve(&self, treasure_map: &HashMap<String, Node>) -> Coo {
        match self {
            Inst::Between([lhs, rhs]) => {
                let (lhs_res, rhs_res) = (
                    treasure_map[lhs].resolve(treasure_map),
                    treasure_map[rhs].resolve(treasure_map),
                );
                let diff_0 = (lhs_res.0[0] - rhs_res.0[0]) / 2;
                let diff_1 = (lhs_res.0[1] - rhs_res.0[1]) / 2;
                let coo = Coo([rhs_res.0[0] + diff_0, rhs_res.0[1] + diff_1]);

                println!("{lhs} = {lhs_res:?}");
                println!("{rhs} = {rhs_res:?}");
                coo
            }
            Inst::DistFrom { offset, from } => {
                let from_res = treasure_map[from].resolve(treasure_map);
                let coo = Coo([from_res.0[0] + offset[0], from_res.0[1] + offset[1]]);
                println!("{from} = {from_res:?}");
                coo
            }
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
    Inst::Between([lhs.to_string(), rhs.to_string()])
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
    Relative(Inst),
}

impl From<&str> for Node {
    fn from(value: &str) -> Self {
        match value {
            line if line.starts_with("is at") => Node::Resolved(line.into()),
            line => Node::Relative(line.into()),
        }
    }
}

impl Node {
    fn resolve(&self, treasure_map: &HashMap<String, Node>) -> Coo {
        match self {
            Node::Resolved(coo) => *coo,
            Node::Relative(inst) => inst.resolve(treasure_map),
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
        match line.split_once(' ') {
            Some((key, rest)) => result.insert(key.to_string(), rest.into()),
            _ => panic!("No key in line: {line:?}"),
        };
    }
    result
}

fn find_treasure(treasure_map: HashMap<String, Node>, start: &str) -> Coo {
    treasure_map[start].resolve(&treasure_map)
}

fn part1() {
    let treasure_map = parse(
        r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#
            .split_terminator('\n')
            .map(|line| line.to_string()),
    );

    let treasure_map = parse(read_file());

    let coo = find_treasure(treasure_map, "SHOVEL");
    println!("SHOVEL: {coo:?}");
}

fn main() {
    part1()
}
