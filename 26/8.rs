use std::io::{self, BufRead};

fn pw(seed: &str, start: usize, len: usize) -> String {
    let mut extended = seed.chars().collect::<Vec<_>>();
    let mut temp = Vec::new();
    let mut i = 1;
    while start + len > extended.len() {
        temp.clear();
        temp.extend_from_slice(&extended[i-1..2*i-1]);
        temp.reverse();
        extended.extend_from_slice(&temp);
        i += 1;
    }
    extended[start-1..start+len-1].iter().collect()
}

fn main() {
    let mut lines = io::stdin().lock().lines();
    let seed = lines.next().unwrap().unwrap()
        .split(' ').nth(1).unwrap().to_string();
    let pwstart = lines.next().unwrap().unwrap()
        .split(' ').nth(2).unwrap().parse().unwrap();
    let pwlen = lines.next().unwrap().unwrap()
        .split(' ').nth(2).unwrap().parse().unwrap();
    println!("{}", pw(&seed, pwstart, pwlen));
}
