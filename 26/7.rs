use std::io::{self, BufRead};
use std::collections::HashMap;

extern crate regex;
use regex::Regex;

enum Ins {
    At(i32, i32),
    From(String, i32, i32),
    Between(String, String),
}

fn add(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 + b.0, a.1 + b.1)
}

fn mid(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    let c = add(a, b);
    (c.0 / 2, c.1 / 2)
}

fn find(inss: &HashMap<String, Ins>, key: &str, map: &mut HashMap<String, (i32, i32)>) -> (i32, i32) {
    if let Some(p) = map.get(key) {
        return *p;
    }
    let p = match inss.get(key).expect("check instructions") {
        Ins::At(x, y) => (*x, *y),
        Ins::From(other, dx, dy) => add(find(inss, &other, map), (*dx, *dy)),
        Ins::Between(b, c) => mid(find(inss, &b, map), find(inss, &c, map)),
    };
    map.insert(key.to_string(), p);
    p
}

fn find_shovel(inss: &HashMap<String, Ins>) -> (i32, i32) {
    let mut map = HashMap::new();
    find(inss, "SHOVEL", &mut map)
}

fn parse_line(inp: &str) -> (String, Ins) {
    let re_at = Regex::new(r"(.+) is at (\d+),(\d+)").unwrap();
    let re_from = Regex::new(r"(.+) is ([\d\-\+]+),([\d\-\+]+) from (.+)").unwrap();
    let re_between = Regex::new(r"(.+) is between (.+) and (.+)").unwrap();
    if let Some(cap) = re_at.captures(inp) {
        let a = cap.get(1).unwrap().as_str().to_string();
        let x:i32 = cap.get(2).unwrap().as_str().parse().unwrap();
        let y:i32 = cap.get(3).unwrap().as_str().parse().unwrap();
        (a, Ins::At(x, y))
    } else if let Some(cap) = re_from.captures(inp) {
        let a = cap.get(1).unwrap().as_str().to_string();
        let d = cap.get(4).unwrap().as_str().to_string();
        let dx:i32 = cap.get(2).unwrap().as_str().parse().unwrap();
        let dy:i32 = cap.get(3).unwrap().as_str().parse().unwrap();
        (a, Ins::From(d, dx, dy))
    } else if let Some(cap) = re_between.captures(inp) {
        let a = cap.get(1).unwrap().as_str().to_string();
        let b = cap.get(2).unwrap().as_str().to_string();
        let c = cap.get(3).unwrap().as_str().to_string();
        (a, Ins::Between(b, c))
    } else {
        panic!("bad input");
    }
}

fn main() {
    let instructions: HashMap::<_, _> = io::stdin().lock().lines()
        .map(|line| parse_line(&line.unwrap()))
        .collect();
    println!("{:?}", find_shovel(&instructions));
}

