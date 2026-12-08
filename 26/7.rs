use std::io::{self, BufRead};
use std::collections::HashSet;

extern crate regex;
use regex::Regex;

type Pt = (i32, i32);

fn printgauss(matrix: &Vec<Vec<f32>>) {
    for r in matrix {
        for c in r {
            print!(" {:3}", c);
        }
        println!();
    }
}

fn normalize(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    for row in 0..rows {
        let pos = matrix[row].iter().position(|v| v.abs() > 0.0001);
        if let Some(col) = pos {
            let factor = 1.0 / matrix[row][col];
            for v in &mut matrix[row][col..] {
                *v *= factor;
            }
        }
    }
    matrix
}

fn backsubst(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    let cols = matrix[0].len();
    for row in (1..rows).rev() {
        if let Some(col) = matrix[row].iter().position(|&v| v.abs() > 0.0001) {
            let (upper, lower) = matrix.split_at_mut(row);
            for u in upper {
                let factor = u[col] / lower[0][col];
                for (yv, rv) in u[0..cols].iter_mut().zip(lower[0].iter()) {
                    *yv -= factor * rv;
                }
            }
        }
    }
    matrix
}

// Ax=b, matrix is [A b], seeking x
fn rungauss(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    let cols = matrix[0].len() - 1; // cols of A only
    let mut row = 0;
    for col in 0..cols {
        let best_row = (row..rows)
            .rev() // max_by_key returns last so simplify a bit
            .map(|y| (y, matrix[y][col]))
            .max_by_key(|&(_, m)| (m.abs() * 100000.0) as i32)
            .unwrap().0;
        if matrix[best_row][col].abs() > 0.0001 {
            if best_row != row {
                let (top, bot) = matrix.split_at_mut(best_row);
                std::mem::swap(&mut top[row], &mut bot[0]);
            }

            let (upper, lower) = matrix.split_at_mut(row + 1);
            for l in lower {
                let factor = l[col] / upper[row][col];
                for (yv, rv) in l[col..].iter_mut().zip(upper[row][col..].iter()) {
                    *yv -= factor * rv;
                }
            }

            row += 1;
            if row == rows {
                break;
            }
        }
    }
    matrix
}

fn gauss(inss: &[(String, Ins)], what: &str, f: impl Fn(Pt) -> i32) -> i32 {
    let mut names = HashSet::<&str>::new();
    for (a, eq) in inss {
        names.insert(a);
        match eq {
            Ins::At(_) => { },
            Ins::From(b, _) => { names.insert(b); },
            Ins::Between(b, c) => { names.insert(b); names.insert(c); }
        }
    }
    let mut names: Vec<&str> = names.into_iter().collect();
    names.sort();
    let n = names.len();
    // each row: one equation, order is arbitrary
    // each col: contributions per variable (node pos)
    let ni = |na: &str| names.iter().position(|&nb| na == nb).unwrap();

    let matrix: Vec<Vec<f32>> = inss.iter().enumerate().map(|(_i, (a, ins))| {
        let mut v = vec![0.0; n + 1];
        match ins {
            // a = p
            Ins::At(p) => { v[ni(a)] = 1.0; v[n] = f(*p) as f32; },
            // a = b + p, a - b = p
            Ins::From(b, p) => { v[ni(a)] = 1.0; v[ni(b)] = -1.0; v[n] = f(*p) as f32; },
            // a = (b + c) / 2, 2a - b - c = 0
            Ins::Between(b, c) => { v[ni(a)] = 2.0; v[ni(b)] = -1.0; v[ni(c)] = -1.0; }
        }
        v
    }).collect();

    let norm = normalize(backsubst(rungauss(matrix)));
    if false {
        printgauss(&norm);
    }
    norm.iter()
        .find(|v| (v[ni(what)] - 1.0).abs() < 0.1)
        .expect("not solved?")[n].round() as i32
}


#[derive(Clone)]
enum Ins {
    At(Pt),
    From(String, Pt),
    Between(String, String),
}

fn find_treasure(inss: &[(String, Ins)], what: &str) -> Pt {
    (gauss(inss, what, |pt| pt.0),
    gauss(inss, what, |pt| pt.1))
}

fn parse_line(inp: &str) -> (String, Ins) {
    let re_at = Regex::new(r"(.+) is at (\d+),(\d+)").unwrap();
    let re_from = Regex::new(r"(.+) is ([\d\-\+]+),([\d\-\+]+) from (.+)").unwrap();
    let re_between = Regex::new(r"(.+) is between (.+) and (.+)").unwrap();
    if let Some(cap) = re_at.captures(inp) {
        let a = cap.get(1).unwrap().as_str().to_string();
        let x:i32 = cap.get(2).unwrap().as_str().parse().unwrap();
        let y:i32 = cap.get(3).unwrap().as_str().parse().unwrap();
        (a, Ins::At((x, y)))
    } else if let Some(cap) = re_from.captures(inp) {
        let a = cap.get(1).unwrap().as_str().to_string();
        let d = cap.get(4).unwrap().as_str().to_string();
        let dx:i32 = cap.get(2).unwrap().as_str().parse().unwrap();
        let dy:i32 = cap.get(3).unwrap().as_str().parse().unwrap();
        (a, Ins::From(d, (dx, dy)))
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
    let mut instructions: Vec::<_> = io::stdin().lock().lines()
        .map(|line| parse_line(&line.unwrap()))
        .collect();
    println!("{:?}", find_treasure(&mut instructions, "SHOVEL"));
    if instructions.iter().any(|i| i.0 == "X") {
        println!("{:?}", find_treasure(&mut instructions, "X"));
    }
}

