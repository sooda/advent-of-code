use std::io::{self, BufRead};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
enum Key {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Bksp
}
use Key::*;

fn oct(mut a: i32) -> i32 {
    let mut b = 0;
    let mut mul = 1;
    while a > 0 {
        b += (a % 8) * mul;
        mul *= 10;
        a /= 8;
    }
    b
}

fn repl(mut a: i32, from: i32, to: i32) -> i32 {
    if a == 0 && from == 0 {
        return to;
    }
    let mut b = 0;
    let mut mul = 1;
    while a > 0 {
        let digit = a % 10;
        b += if digit != from { digit } else { to } * mul;
        mul *= 10;
        a /= 10;
    }
    b
}

fn operate_raw(key: Key, a: i32) -> i32 {
    match key {
        Append(b) => a * 10 + b,
        Mul(b) => a * b,
        Div(b) => a / b,
        Replace(b, c) => repl(a, b, c),
        Oct => oct(a),
        Bksp => a / 10,
    }
}

fn operate(key: Key, a: i32) -> i32 {
    let b = operate_raw(key, a);
    if b <= 9999 {
        b
    } else {
        a
    }
}

fn seek(keys: &[Key], num: i32, remaining: i32, set: &mut HashSet<i32>, seen: &mut HashSet<(i32, i32)>) {
    if !seen.insert((num, remaining)) {
        return;
    }
    if remaining == 0 {
        set.insert(num);
        return;
    }
    seek(keys, num, remaining - 1, set, seen);
    for &k in keys {
        seek(keys, operate(k, num), remaining - 1, set, seen);
    }
}

fn every_reachable_3(keys: &[Key]) -> i32 {
    let mut set = HashSet::new();
    seek(keys, 0, 3, &mut set, &mut HashSet::new());
    set.iter().sum()
}

fn every_reachable_n(keys: &[Key]) -> i32 {
    let mut set = HashSet::new();
    let mut seen = HashSet::new();
    let mut prev_len = 0;
    for depth in 1.. {
        seek(keys, 0, depth, &mut set, &mut seen);
        if set.len() == prev_len {
            break;
        }
        prev_len = set.len();
    }
    set.iter().sum()
}

fn parse(repr: &str) -> Key {
    let chs = repr.chars().collect::<Vec<_>>();
    let p = |digit| (digit as u8 - b'0').into();
    match chs[..] {
        ['[', digit, ']'] => Append(p(digit)),
        ['[', '*', digit, ']'] => Mul(p(digit)),
        ['[', '/', digit, ']'] => Div(p(digit)),
        ['[', dig1, '-', '>', dig2, ']'] => Replace(p(dig1), p(dig2)),
        ['[', 'o', 'c', 't', ']'] => Oct,
        ['[', 'b', 'k', 's', 'p', ']'] => Bksp,
        _ => panic!("cannot parse")
    }
}

fn main() {
    let keys: Vec<_> = io::stdin().lock().lines()
        .next().unwrap().unwrap()
        .split(' ').map(|sp| parse(sp)).collect();
    assert_eq!(operate(Append(3), 0), 3);
    assert_eq!(operate(Append(3), 3), 33);
    assert_eq!(operate(Mul(11), 0), 0);
    assert_eq!(operate(Mul(11), 123), 1353);
    assert_eq!(operate(Div(7), 118), 16);
    assert_eq!(operate(Div(7), 16), 2);
    assert_eq!(operate(Replace(1, 8), 101), 808);
    assert_eq!(operate(Replace(0, 8), 0), 8);
    assert_eq!(operate(Oct, 123), 173);
    assert_eq!(operate(Oct, 173), 255);
    assert_eq!(operate(Bksp, 26), 2);
    assert_eq!(operate(Bksp, 2), 0);
    assert_eq!(operate(Bksp, 0), 0);
    println!("{:?}", every_reachable_3(&keys));
    println!("{:?}", every_reachable_n(&keys));
}
