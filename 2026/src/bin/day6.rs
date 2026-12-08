use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    iter::zip,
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

/// BFS from a starting-point to one or more end-points
/// returns the first path found to one of the ends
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
    panic!("No path found from: {:?}, to: {:?}", start, ends);
}

/// BFS from multiple start points to a shared node at specific distance
/// This prevents a false positive by radiating from all start-points, so the path returned
/// will be the first node that is at-least distance from all start points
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

/// find the node in the middle of the square
fn part1() {
    let adjacencies = parse(read_file());
    let corners_ = corners(&adjacencies);
    let distance = shortest_path(corners_[0], &corners_, &adjacencies).len();
    let middle_node = node_at_distance(&corners_, distance, &adjacencies);

    println!("Node in the middle: {middle_node}");
}

/// find the coordinate of a node, given the coordinates of 3 others
/// uses trilateration in a Manhatten coordinate system.
fn part2() {
    //     let adjacencies = parse(
    //         r#"7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3"#
    //             .split_terminator('\n')
    //             .map(|line| line.to_string()),
    //     );
    //     let target = 7;
    //     let beacon1 = (11, 20); // node 1
    //     let beacon2 = (10, 22); // node 2
    //     let beacon3 = (12, 20); // node 3

    let adjacencies = parse(read_file());
    let target = 2026;
    // find the candidates for our target node 2026
    let candidates = find_coordinates(&adjacencies, target);
    println!("{candidates:?}");
    // answer is 46,38, it was one out of 5 possibilities which I just tried to insert as the answer
    // I don't have a way of narrowing it down without rebuilding the entire gid, which I don't want
    // to do...
}

fn find_coordinates(
    adjacencies: &HashMap<usize, HashSet<usize>>,
    target: usize,
) -> HashSet<(isize, isize)> {
    let beacon1 = (47, 30); // node 1
    let beacon2 = (29, 59); // node 2
    let beacon3 = (56, 35); // node 3

    // println!("{beacon1:?}, {beacon2:?}, {beacon3:?}");

    // find distances from beacons to target
    let d1_path = shortest_path(1, &[target], adjacencies);
    let d1 = d1_path.len() as isize - 1;
    let d2 = shortest_path(2, &[target], adjacencies).len() as isize - 1;
    let d3 = shortest_path(3, &[target], adjacencies).len() as isize - 1;

    // println!("d1: {d1}, d2: {d2}, d3: {d3}");
    // println!("d1 path: {d1_path:?}");

    // Rotate the beacons 45 degrees, making their distance triangles into squares
    let us = [
        beacon1.0 + beacon1.1,
        beacon2.0 + beacon2.1,
        beacon3.0 + beacon3.1,
    ];
    let vs: [isize; 3] = [
        beacon1.0 - beacon1.1,
        beacon2.0 - beacon2.1,
        beacon3.0 - beacon3.1,
    ];

    // get the highest left edge
    let low_u = [us[0] - d1, us[1] - d2, us[2] - d3]
        .into_iter()
        .max()
        .unwrap();
    // get the lowest right edge
    let hi_u = [us[0] + d1, us[1] + d2, us[2] + d3]
        .into_iter()
        .min()
        .unwrap();
    // get the highest bottom edge
    let low_v = [vs[0] - d1, vs[1] - d2, vs[2] - d3]
        .into_iter()
        .max()
        .unwrap();
    // get the lowest top edge
    let hi_v = [vs[0] + d1, vs[1] + d2, vs[2] + d3]
        .into_iter()
        .min()
        .unwrap();

    // Test each edge of the square for its distance
    // These are the possible locations the target could be in
    let mut posibilities = HashSet::new();

    for u in low_u..=hi_u {
        for v in low_v..=hi_v {
            // Check if all distances match
            if zip(zip(us, vs), [d1, d2, d3])
                .all(|((a, b), d)| [(u - a).abs(), (v - b).abs()].iter().max().unwrap() == &d)
            {
                // Rotate back int x/y plane
                let result = ((u + v) / 2, (u - v) / 2);
                posibilities.insert(result);
            }
        }
    }
    // println!("node {target} coordinates: {:?}", posibilities);
    posibilities
}

fn main() {
    // part1();
    part2();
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
