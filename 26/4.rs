use std::io::{self, BufRead};

const ALPHABET: &str = "roygbv";

fn search(code: &[char], built: Vec<char>, log: &mut Vec<Vec<char>>) {
    match code.first() {
        None => {
            log.push(built);
        },
        Some('?') => {
            for a in ALPHABET.chars() {
                let mut v = built.clone();
                v.push(a);
                search(&code[1..], v, log);
            }
        },
        Some(&ch) => {
            let mut v = built.clone();
            v.push(ch);
            search(&code[1..], v, log);
        }
    }
}

fn reduce(code: &[char]) -> Vec<char> {
    for cyclelen in 1..code.len() {
        let cycle = code[..cyclelen].iter().cycle();
        let remaining = code[cyclelen..].iter();
        if cycle.zip(remaining).all(|(c, r)| c == r) {
            return code[..cyclelen].to_vec();
        }
    }
    code.to_vec()
}

fn fewest_instructions(code: &[char]) -> usize {
    if code.iter().filter(|&&ch| ch != '?').count() <= 1 {
        // cut trivial cases off: -85% time consumption
        return 1;
    }
    // find recursively all possible, put in list
    let mut candidates = Vec::new();
    search(code, Vec::new(), &mut candidates);
    // reduce each from repetitions rgbrgbrgbr -> rgb (but not rgbrgbv)
    // get (any of) shortest remaining
    candidates.iter()
        .map(|code| reduce(code))
        .map(|code| code.len())
        .min().expect("empty candidates??")
}

fn total_instructions(barcodes: &[Vec<char>]) -> usize {
    barcodes.iter().map(|b| fewest_instructions(b)).sum()
}

fn main() {
    let barcodes: Vec<_> = io::stdin().lock().lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();
    println!("{:?}", total_instructions(&barcodes));
}
