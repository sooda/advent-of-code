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

fn series_sum(n: usize) -> usize {
    // 1
    //  23
    //    456
    //       7890
    // 0, 1, 3, 6, 10, 15, 21, 28, ...
    n * (n + 1) / 2
}

// find n from n * (n + 1) / 2 = sum <=> n^2 + n - 2 * sum = 0
fn sum_n(sum: usize) -> usize {
    let sum = sum as i64;
    ((-1 + (1 + 8 * sum).isqrt()) / 2) as usize
}

// 000000000111111111
// 123456789012345678 (place)
// 0123
// .   0 (tot 1)
//  ..  21 (tot 3)
//   ...  032 (tot 6)
//    ....   1203 (tot 10)
//     .....     30120 (tot 15)
//     000000000111111
//     123456789012345 (i)
//  ^   b^       B ^ sample
// follow the ^ right to left
// sample: place 17, seedsize 4, i 13, n 4, base 11 (at B), offset 2, n+n-offset+1=7
// at 7:   place 7,  seedsize 4, i 3, n 1, base 2 (at b), offset 1, n+n-offset+1=2
// at 2: 2 < 4
// 1-based
fn seek_pos(place: usize, seedsize: usize) -> usize {
    if place <= seedsize {
        place
    } else {
        // id in a sequence after seed
        let i = place - seedsize;
        // preceded by n terms of arithmetic progression
        let n = sum_n(i - 1);
        // first item position of this run
        let base = series_sum(n) + 1;
        // and we've advanced this much from it (0-based)
        let offset = i - base;
        // the run starts decoding at n, and our elements go backwards
        seek_pos(n + n - offset + 1, seedsize)
    }
}

fn pw_fast(seed: &str, start: usize, len: usize) -> String {
    (start..start+len).map(|place| {
        seed.chars().nth(seek_pos(place, seed.len()) - 1).unwrap()
    }).collect()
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
    println!("{}", pw_fast(&seed, pwstart, pwlen));
    println!("{}", pw_fast(&seed, 100000000000000 + pwstart, pwlen));
}
