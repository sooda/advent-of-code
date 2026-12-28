use std::io::{self, BufRead};

#[derive(Debug)]
struct Ins {
    sign: i64,
    x: i64,
    cond: Option<(bool, i64)>, // true for >, false for <
}

fn findall(prog: &[Ins], result: i64) -> i64 {
    let mut ranges = Vec::new();
    // min, max, prev sign, prev offset, weight
    // weight is how many alias to this, including this
    ranges.push((std::i64::MIN, std::i64::MAX, 1, 0, 1));
    let mut nextranges = Vec::new();

    for ins in prog.iter() {
        for ai in 0..ranges.len() {
            let (amin, amax, aprev_sign, aprev_offset, aweight) = ranges[ai];
            let gmina = aprev_sign * amin + aprev_offset;
            let gmaxa = aprev_sign * amax + aprev_offset;
            let mut auniq = true;
            for b in ranges.iter_mut().skip(ai + 1) {
                let (bmin, bmax, bprev_sign, bprev_offset, bweight) = b;
                let gminb = *bprev_sign * *bmin + *bprev_offset;
                let gmaxb = *bprev_sign * *bmax + *bprev_offset;
                if (gmina, gmaxa) == (gminb, gmaxb) {
                    auniq = false;
                    *bweight += aweight;
                    break;
                }
            }
            if auniq {
                nextranges.push(ranges[ai]);
            }
        }
        ranges.clear();
        std::mem::swap(&mut ranges, &mut nextranges);

        for &(min, max, prev_sign, prev_offset, weight) in &ranges {
            let (sign, offset) = (ins.sign * prev_sign, ins.x + ins.sign * prev_offset);

            if let Some(cond) = ins.cond {
                // acc0 = prev_sign * acc + prev_offset
                // acc1 = stuff if acc0 > 1055 => (prev_sign * acc + prev_offset) > 1055
                // for prevpos: acc > 1055 - prev_offset, for !prevpos: acc < prev_offset - 1055
                // acc1 = stuff if acc0 < 460 => (prev_sign * acc + prev_offset) < 460
                // for prevpos: acc < 460 - prev_offset, for !prevpos: acc > prev_offset - 460
                let cond_off = cond.1 - prev_offset;
                let (nextmin, nextmax, elsemin, elsemax) = match (cond.0, prev_sign == 1) {
                    // accp > self - prev, accp <= self - prev
                    (true, true)   => (cond_off + 1, max,    min, cond_off),
                    // accp < prev - self, accp >= prev - self
                    (true, false)  => (min, -(cond_off + 1), -cond_off, max),
                    // accp < self - prev, accp >= self - prev
                    (false, true)  => (min, cond_off - 1,    cond_off, max),
                    // accp > prev - self, accp <= prev - self
                    (false, false) => (-(cond_off - 1), max, min, -cond_off),
                };
                if nextmin <= nextmax {
                    nextranges.push((nextmin.max(min), nextmax.min(max),
                        sign, offset, weight));
                }
                if elsemin <= elsemax {
                    nextranges.push((elsemin.max(min), elsemax.min(max),
                        prev_sign, prev_offset, weight));
                }
            } else {
                // nop min/max, just operate
                nextranges.push((min, max, sign, offset, weight));
            }

        }
        ranges.clear();
        std::mem::swap(&mut ranges, &mut nextranges);
    }

    let mut total = 0;
    for &(min, max, prev_sign, prev_offset, weight) in &ranges {
        // result = sign * acc0 + offset, min <= acc <= max, sign is -1 or 1
        //   acc0 = (result - offset) / sign, multiplying works as well
        let begin = prev_sign * (result - prev_offset);
        if begin >= min && begin <= max {
            total += weight;
            let res = run(prog, begin);
            assert_eq!(res, result);
        }
    }
    total
}

fn run(prog: &[Ins], mut acc: i64) -> i64 {
    for ins in prog {
        if let Some(cond) = ins.cond {
            if (cond.0 && !(acc > cond.1)) || (!cond.0 && !(acc < cond.1)) {
                continue;
            }
        }
        acc = ins.sign * acc + ins.x;
    }
    acc
}

// acc = acc + 48 if acc < 460
// acc = 1538 - acc
// acc = 2109 - acc if acc > 1055
fn parse(line: &str) -> Ins {
    let words = line.split_whitespace().collect::<Vec<_>>();
    let (sign, x) = if words[2] == "acc" {
        (1, words[4].parse().unwrap())
    } else {
        (-1, words[2].parse().unwrap())
    };
    let cond = if words.get(5) == Some(&"if") {
        Some((words[7] == ">", words[8].parse().unwrap()))
    } else {
        None
    };
    Ins { sign, x, cond }
}

fn main() {
    let program: Vec<Ins> = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect();
    println!("{:?}", run(&program, 2026));
    println!("{:?}", findall(&program, 2026));
}
