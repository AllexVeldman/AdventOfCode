use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

fn parse(inp: impl Iterator<Item = String>) -> HashMap<usize, HashSet<usize>> {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in inp {
        // 1-2,3,4
        let (node, edges) = line.split_once('-').unwrap();
        let node = node.parse::<usize>().unwrap();
        for edge in edges.split_terminator(',') {
            let edge = edge.parse::<usize>().unwrap();
            adj.entry(node).or_default().insert(edge);
            adj.entry(edge).or_default().insert(node);
        }
    }
    adj
}

fn read_file() -> impl Iterator<Item = String> {
    let f = File::open("day6.txt").unwrap();
    BufReader::new(f).lines().map(|line| line.unwrap())
}

/// BFS from one corner to the next
fn shortest_path(
    start: usize,
    ends: &[usize],
    adjecencies: &HashMap<usize, HashSet<usize>>,
) -> Vec<usize> {
    let mut visited: HashSet<usize> = HashSet::from([start]);

    // build the initial queue
    let mut queue = VecDeque::new();
    for edge in adjecencies[&start].iter() {
        queue.push_back(vec![start, *edge]);
    }

    while let Some(path) = queue.pop_front() {
        let node = path.last().unwrap();
        if visited.contains(node) {
            continue;
        }
        visited.insert(*node);
        if ends.contains(node) {
            return path;
        }
        for edge in adjecencies[node].iter() {
            let mut next = path.clone();
            next.push(*edge);
            queue.push_back(next);
        }
    }
    panic!("No path found");
}

/// BFS from two start points to a shared node at specific distance
fn node_at_distance(
    starts: &[usize],
    distance: usize,
    adjacencies: &HashMap<usize, HashSet<usize>>,
) -> usize {
    let mut visited: HashSet<usize> = starts.iter().copied().collect();

    // build the initial queue
    let mut queue = VecDeque::new();
    for start in starts.iter() {
        for edge in adjacencies[start].iter() {
            queue.push_back(vec![*start, *edge]);
        }
    }

    while let Some(path) = queue.pop_front() {
        let node = path.last().unwrap();
        if visited.contains(node) {
            continue;
        }
        visited.insert(*node);
        if path.len() == distance {
            println!("{:?}", path);
            return *path.last().unwrap();
        }
        for edge in adjacencies[node].iter() {
            let mut next = path.clone();
            next.push(*edge);
            queue.push_back(next);
        }
    }
    panic!("No path found");
}

/// Return the 4 corners
fn corners(adjacencies: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
    let mut corners = Vec::new();
    for (key, edges) in adjacencies.iter() {
        if edges.len() == 2 {
            corners.push(*key);
        }
    }
    corners
}

fn main() {
    let adjacencies = parse(read_file());
    let corners_ = corners(&adjacencies);
    let distance = shortest_path(corners_[0], &corners_, &adjacencies).len();
    let middle_node = node_at_distance(&corners_, distance, &adjacencies);

    println!("Node in the middle: {middle_node}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let inp = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#
            .split_terminator('\n')
            .map(|line| line.to_string());
        let adjacencies = parse(inp);
        assert_eq!(adjacencies[&6], [9, 8, 5, 1].into());
        assert_eq!(adjacencies[&3], [1, 8].into());

        // assert_eq!(shortest_path(4, &[4, 7, 2], &adjacencies), vec![]);
        // assert_eq!(corners(&adjacencies), vec![4, 3, 2, 7]);
        let corners_ = corners(&adjacencies);
        let distance = shortest_path(corners_[0], &corners_, &adjacencies).len();
        assert_eq!(node_at_distance(&corners_, distance, &adjacencies), 6);
    }
}
