use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
struct ID(i32);

impl From<i32> for ID {
    fn from(value: i32) -> Self {
        ID(value)
    }
}

fn count_by_id(ids: Vec<ID>) -> HashMap<ID, i32> {
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    counts
}

fn top_k(id_counts: &HashMap<ID, i32>, k: i32) -> Vec<ID> {
    let mut topk: Vec<(ID, i32)> = Vec::with_capacity(k as usize + 1);

    for (id, count) in id_counts.iter() {
        if topk.len() < 3 {
            topk.push((*id, *count));
        } else {
            let mut new_idx = None;
            for (idx, (_top_k_id, topk_count)) in topk.iter().enumerate() {
                if topk_count < count {
                    new_idx = Some(idx);
                    break;
                }
            }
            if let Some(idx) = new_idx {
                topk.insert(idx, (*id, *count));
                topk.pop();
            }
        }
    }

    topk.into_iter().map(|(id, _)| id).collect()
}

fn bottom_k(id_counts: &HashMap<ID, i32>, k: i32) -> Vec<ID> {
    let mut bottomk: Vec<(ID, i32)> = Vec::with_capacity(k as usize + 1);

    for (id, count) in id_counts.iter() {
        if bottomk.len() < 3 {
            bottomk.push((*id, *count));
        } else {
            let mut new_idx = None;
            for (idx, (_top_k_id, bottomk_count)) in bottomk.iter().enumerate() {
                if bottomk_count > count {
                    new_idx = Some(idx);
                    break;
                }
            }
            if let Some(idx) = new_idx {
                bottomk.insert(idx, (*id, *count));
                bottomk.pop();
            }
        }
    }

    bottomk.into_iter().map(|(id, _)| id).collect()
}

fn read_file() -> Vec<ID> {
    let f = File::open("day1.txt").unwrap();
    let reader = BufReader::new(f);
    reader
        .lines()
        .map(|line| line.unwrap().trim().parse::<i32>().unwrap().into())
        .collect()
}

pub fn main() {
    let id_counts = count_by_id(read_file());
    let top = top_k(&id_counts, 3);
    let bottom = bottom_k(&id_counts, 3);
    println!("Top 3: {}", top.iter().fold(1, |acc, rhs| acc * rhs.0));
    println!("Top 3: {}", bottom.iter().fold(1, |acc, rhs| acc * rhs.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day1() {
        let input: Vec<ID> = Vec::from([
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ])
        .into_iter()
        .map(ID::from)
        .collect();

        let result = count_by_id(input);
        assert_eq!(result[&ID(57)], 6);

        let top = top_k(&result, 3);
        assert_eq!(top.iter().fold(1, |acc, rhs| acc * rhs.0), 186276);
    }
}
