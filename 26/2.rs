use std::io::{self, BufRead};

fn travel_distance(instructions: &[char]) -> usize {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos = 0;
    for &stop in instructions {
        pos += 1;
        while waypoints[pos % waypoints.len()] != stop {
            pos += 1;
        }
    }
    pos
}

fn main() {
    let instructions: Vec<char> = io::stdin().lock().lines()
        .next().unwrap().unwrap()
        .chars().collect();
    println!("{:?}", travel_distance(&instructions));
}
