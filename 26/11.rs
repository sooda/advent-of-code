use std::io::{self, BufRead};

struct Ins {
    pos_acc: bool,
    x: i64,
    cond: Option<(bool, i64)>, // true for >, false for <
}

fn run(prog: &[Ins], mut acc: i64) -> i64 {
    for ins in prog {
        if let Some(cond) = ins.cond {
            if (cond.0 && !(acc > cond.1)) || (!cond.0 && !(acc < cond.1)) {
                continue;
            }
        }
        acc = if ins.pos_acc { acc } else { -acc } + ins.x;
    }
    acc
}

// acc = acc + 48 if acc < 460
// acc = 1538 - acc
// acc = 2109 - acc if acc > 1055
fn parse(line: &str) -> Ins {
    let words = line.split_whitespace().collect::<Vec<_>>();
    let (pos_acc, x) = if words[2] == "acc" {
        (true, words[4].parse().unwrap())
    } else {
        (false, words[2].parse().unwrap())
    };
    let cond = if words.get(5) == Some(&"if") {
        Some((words[7] == ">", words[8].parse().unwrap()))
    } else {
        None
    };
    Ins { pos_acc, x, cond }
}

fn main() {
    let program: Vec<Ins> = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect();
    println!("{:?}", run(&program, 2026));
}
