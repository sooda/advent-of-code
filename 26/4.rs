use std::io::{self, BufRead};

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
    1 + (1..=code.len())
        .position(|cs| try_cycle(code, cs))
        .expect("impossible")
}

fn total_instructions(barcodes: &[Vec<char>]) -> usize {
    barcodes.iter().map(|b| minimal_sequence(b)).sum()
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
