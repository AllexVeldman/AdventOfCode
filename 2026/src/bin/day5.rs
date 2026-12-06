#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Operation {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace { old: char, new: char },
    Oct,
    Bksp,
}

use std::collections::HashSet;

use Operation::{Append, Bksp, Div, Mul, Oct, Replace};

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        match value {
            // `[*9]`
            value if value.starts_with("[*") => {
                Mul(value.chars().nth(2).unwrap().to_digit(10).unwrap() as usize)
            }
            // `[/9]`
            value if value.starts_with("[/") => {
                Div(value.chars().nth(2).unwrap().to_digit(10).unwrap() as usize)
            }
            // `[9]`
            value if value.len() == 3 => {
                Append(value.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
            }
            // `[1->9]`
            value if value.contains('-') => Replace {
                old: value.chars().nth(1).unwrap(),
                new: value.chars().nth(4).unwrap(),
            },
            // `[oct]`
            value if value.contains('o') => Oct,
            // `[bksp]`
            value if value.contains('b') => Bksp,
            value => panic!("Invalid input: {}", value),
        }
    }
}

impl Operation {
    fn apply(&self, input: usize) -> usize {
        match self {
            Append(value) if input == 0 => *value,
            Append(value) => input * 10 + value,
            Mul(value) => input * value,
            Div(value) => input / value,
            Replace { old, new } => format!("{input}")
                .replace(*old, &new.to_string())
                .parse::<usize>()
                .unwrap(),
            Oct => format!("{input:o}").parse::<usize>().unwrap(),
            Bksp => input / 10,
        }
    }
}

struct IterOps {
    inp: Vec<Operation>,
    remaining: Vec<Operation>,
}

impl IterOps {
    fn new(start: Vec<Operation>, options: &Vec<Operation>) -> Self {
        IterOps {
            inp: start,
            remaining: options.clone(),
        }
    }
}

impl Iterator for IterOps {
    type Item = Vec<Operation>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }
        let mut next = self.inp.clone();
        next.push(self.remaining.pop().unwrap());
        Some(next)
    }
}

/// Parse the available buttons into operations
fn parse(input: &str) -> Vec<Operation> {
    input.split_terminator(' ').map(Operation::from).collect()
}

/// Apply a list of operations starting with 0
fn apply(ops: &[Operation]) -> usize {
    // println!("{ops:?}");
    ops.iter().fold(0, |acc, op| {
        let res = op.apply(acc);
        // check for 4 digits max
        if res / 10000 == 0 { res } else { acc }
    })
}

/// Return the possible permutations of a max length
fn permutations(ops: Vec<Operation>) {
    let mut results = HashSet::new();
    for op in ops.iter() {
        // [1]
        let inp = vec![*op];
        add_results(&mut results, inp, &ops);
    }
    println!("{}", results.iter().sum::<usize>());
}

fn add_results(results: &mut HashSet<usize>, input: Vec<Operation>, ops: &Vec<Operation>) {
    for perm in IterOps::new(input, ops) {
        let out = apply(&perm);
        if results.insert(out) {
            add_results(results, perm, ops);
        }
    }
}

fn main() {
    let inp = "[6] [*8] [9] [oct] [bksp] [*9] [/3] [0->5] [1->9]";
    // let inp = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    permutations(parse(inp));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let inp = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let parsed = parse(inp);
        assert_eq!(
            parsed,
            vec![
                Append(9),
                Mul(9),
                Div(2),
                Replace { old: '1', new: '9' },
                Oct,
                Bksp
            ]
        )
    }

    #[test]
    fn test_op() {
        assert_eq!(Append(9).apply(10), 109);
        assert_eq!(Append(9).apply(0), 9);
        assert_eq!(Mul(9).apply(10), 90);
        assert_eq!(Div(2).apply(9), 4);
        assert_eq!(Replace { old: '1', new: '9' }.apply(101), 909);
        assert_eq!(Oct.apply(123), 173);
        assert_eq!(Bksp.apply(123), 12);
    }

    #[test]
    fn test_apply() {
        assert_eq!(apply(&parse("[9] [oct] [bksp]")), 1);
        assert_eq!(apply(&parse("[9] [*9] [oct]")), 121);
    }
}
