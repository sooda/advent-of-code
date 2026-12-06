use std::io::{self, BufRead};

fn middle(spec: &[(i32, Vec<i32>)]) -> i32 {
    println!("graph G {{");
    for s in spec {
        for q in &s.1 {
            println!("{} -- {}", s.0, q);
        }
    }
    println!("}}");
    // and human steps: just render that with neato and look at it
    //
    // for part 2:
    //   locate two nodes A and B of the 1, 2 or 3, and 2026
    //   find locations from arbitrarily chosen corner origin O, compute relative vector B-A
    //   compare locations of A and B to specified coords for coordinate transform
    //   (or if that did not work because they were on an axis-aligned line, try another pair, but
    //   the "specific coordinates" already states that they're good)
    //   transform location of 2026 to puzzle-spec coords
    //   size (41, 41)
    //
    // TODO: avoid human
    // ID 1 goes at coordinates 47,30.
    // ID 2 goes at coordinates 29,59.
    // ID 3 goes at coordinates 56,35.
    //
    // my 1: hard to find by eye
    // my 2: 7 up, 9 right from bottom left corner
    // my 3: 9 down, 4 left from top right corner = 31 up, 36 right from bottom left corner
    // 2 -> 3: 31-7=24 up, 36-9=27 right
    // 56-29=27 x
    // 35-59=-24 y
    // X grows right, Y grows down
    //
    // my 2026: 13 up, 21 right from bottom left corner
    // counting from ID 2: 13-7=6 up, 21-9=12 right
    // 29+12=41 X, 59 + -6 = 53 Y

    0
}

fn parse(line: &str) -> (i32, Vec<i32>) {
    let mut sp = line.split('-');
    let a = sp.next().unwrap().parse().unwrap();
    let bsp = sp.next().unwrap().split(',');
    let bs = bsp.map(|b| b.parse().unwrap()).collect();
    (a, bs)
}

fn main() {
    let lights: Vec<_> = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect();
    println!("# {:?}", middle(&lights));
}
