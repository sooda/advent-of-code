use std::io::{self, BufRead};

const N: usize = 6;

fn transform(instructions: &[char]) -> Vec<usize> {
    let waypoints = ['o', 'y', 'g', 'b', 'v', 'r'];
    instructions.into_iter()
        .map(|inst| {
            waypoints.iter()
                .position(|wp| wp == inst)
                .unwrap()
        })
        .collect()
}

fn travel_distance(mut pos: usize, instructions: &[usize]) -> usize {
    pos = N - 1 + pos;
    let mut dist = 0;
    for stop in instructions {
        // from waypoint pos % N to waypoint stop % N (note, stop < N)
        // add N to deal with negatives; +1 to go over initial pos == stop
        let steps = (N + stop - (pos + 1) % N) % N;
        pos += steps + 1;
        dist += steps + 1;
    }
    dist
}

fn travel_far(mut instructions: Vec<usize>) -> usize {
    instructions.sort_unstable();
    instructions.reverse();
    // could also "uniq --count" this now and speed up by computing N * steps
    // and considering the thresholds, but hey, the input is only ~1000 long.
    travel_distance(0, &instructions)
}

fn main() {
    let instructions: Vec<char> = io::stdin().lock().lines()
        .next().unwrap().unwrap()
        .chars().collect();
    let instructions = transform(&instructions);
    println!("{:?}", travel_distance(0, &instructions));
    println!("{:?}", travel_far(instructions));
}
