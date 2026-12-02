use std::io::{self, BufRead};

const N: usize = 6;

fn transform(instructions: &[char]) -> Vec<usize> {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    instructions.into_iter()
        .map(|inst| {
            waypoints.iter()
                .position(|wp| wp == inst)
                .unwrap()
        })
        .collect()
}

fn travel_distance(mut pos: usize, instructions: &[usize]) -> usize {
    let mut dist = 0;
    for stop in instructions {
        // from waypoint pos % N to waypoint stop % N
        // pos + 1 to force one full rotation if equal
        let steps = (N + stop - (pos + 1) % N) % N;
        pos += steps + 1;
        dist += steps + 1;
    }
    dist
}

fn travel_far(mut instructions: Vec<usize>) -> usize {
    instructions.sort_unstable();
    // the first jumps are special
    let split = instructions.iter()
        .position(|&i| i != 0)
        .expect("too simple");
    // or more explicitly, travel_distance(0, &instructions[..split]);
    let mut pos = N * split;
    instructions.reverse();
    pos += travel_distance(pos, &instructions[..instructions.len() - split]);
    pos
}

fn main() {
    let instructions: Vec<char> = io::stdin().lock().lines()
        .next().unwrap().unwrap()
        .chars().collect();
    let instructions = transform(&instructions);
    println!("{:?}", travel_distance(0, &instructions));
    println!("{:?}", travel_far(instructions));
}
