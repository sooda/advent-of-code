use std::io::{self, BufRead};

type Map = Vec<Vec<bool>>;

fn square_count(map: &Map) -> usize {
    let sz = map.len(); // w == h
    let mut count = 0;
    for y in 0..sz {
        for x in 0..sz {
            if map[y][x] {
                let xlimit = sz - x - 1;
                let ylimit = sz - y - 1;
                for sq in 1..=xlimit.min(ylimit) {
                    if map[y][x + sq] && map[y + sq][x] && map[y + sq][x + sq] {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn square_count_rot(map: &Map) -> usize {
    let sz = map.len(); // w == h
    let mut count = 0;
    for y in 0..sz {
        for x in 0..sz {
            let xlimit = sz - x - 1;
            let ylimit = sz - y - 1;
            for sq in 1..=xlimit.min(ylimit) {
                for rot in 0..sq {
                    if map[y][x + rot] && map[y + rot][x + sq] && map[y + sq - rot][x] && map[y + sq][x + sq - rot] {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let map: Map = io::stdin().lock().lines()
        .map(|line| line.unwrap().chars().map(|c| c == '#').collect())
        .collect();
    println!("{:?}", square_count(&map));
    println!("{:?}", square_count_rot(&map));
}
