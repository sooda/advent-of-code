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

fn try_cycle(code: &[char], cycle_size: usize) -> bool {
    let chunk_count = (code.len() + cycle_size - 1) / cycle_size;
    for pos in 0..cycle_size {
        let mut chs = code.iter()
            .copied()
            .skip(pos)
            .chain(std::iter::repeat('?'))
            .step_by(cycle_size)
            .take(chunk_count)
            .collect::<Vec<char>>();
        chs.sort();
        chs.dedup();
        if chs.len() != 1 && !(chs.len() == 2 && chs[0] == '?') {
            return false;
        }
    }
    true
}

fn minimal_sequence(code: &[char]) -> usize {
    1 + (1..=code.len()).position(|cs| try_cycle(code, cs)).expect("impossible")
}

fn total_instructions_combined(barcodes: &[Vec<char>]) -> usize {
    let mut combined = Vec::<char>::new();
    for code in barcodes {
        combined.extend(code.into_iter());
    }
    minimal_sequence(&combined)
}

fn main() {
    let barcodes: Vec<_> = io::stdin().lock().lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();
    println!("{:?}", total_instructions(&barcodes));
    println!("{:?}", total_instructions_combined(&barcodes));
}
