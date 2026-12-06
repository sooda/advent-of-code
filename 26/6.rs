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
    // TODO: avoid human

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
