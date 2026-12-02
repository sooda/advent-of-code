use std::io::{self, BufRead};
use std::collections::HashMap;

fn travel_distance(mut pos: usize, instructions: &[char]) -> usize {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut dist = 0;
    for &stop in instructions {
        pos += 1;
        dist += 1;
        while waypoints[pos % waypoints.len()] != stop {
            pos += 1;
            dist += 1;
        }
    }
    dist
}

fn travel_far(instructions: &[char]) -> usize {
    let mut instfreqs = HashMap::new();
    for &stop in instructions {
        *instfreqs.entry(stop).or_insert(0) += 1;
    }
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let bests: HashMap<char, [char; 6]> = [
        ('r', ['r', 'v', 'b', 'g', 'y', 'o']),
        ('o', ['o', 'r', 'v', 'b', 'g', 'y']),
        ('y', ['y', 'o', 'r', 'v', 'b', 'g']),
        ('g', ['g', 'y', 'o', 'r', 'v', 'b']),
        ('b', ['b', 'g', 'y', 'o', 'r', 'v']),
        ('v', ['v', 'b', 'g', 'y', 'o', 'r']),
    ].into_iter().collect();
    let mut pos = 0;
    for _ in instructions {
        let bestlist = bests.get(&waypoints[pos % waypoints.len()]).unwrap();
        for &b in bestlist {
            let n = *instfreqs.entry(b).or_insert(0);
            if n > 0 {
                for _ in 0..n {
                    pos += travel_distance(pos, &[b]);
                }
                *instfreqs.entry(b).or_insert(0) = 0;
            }
        }
    }
    pos
}

fn main() {
    let instructions: Vec<char> = io::stdin().lock().lines()
        .next().unwrap().unwrap()
        .chars().collect();
    println!("{:?}", travel_distance(0, &instructions));
    println!("{:?}", travel_far(&instructions));
}
