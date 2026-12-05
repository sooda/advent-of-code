use std::io::{self, BufRead};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
enum Key {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(char, char),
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

fn operate(key: Key, a: i32) -> i32 {
    match key {
        Append(b) => a * 10 + b,
        Mul(b) => a * b,
        Div(b) => a / b,
        Replace(b, c) => a.to_string().replace(b, &c.to_string()).parse().unwrap(),
        Oct => oct(a),
        Bksp => a / 10,
    }
}

fn seek(keys: &[Key], num: i32, remaining: i32, set: &mut HashSet<i32>) {
    if remaining == 0 {
        set.insert(num);
        return;
    }
    seek(keys, num, remaining - 1, set);
    for &k in keys {
        seek(keys, operate(k, num), remaining - 1, set);
    }
}

fn every_reachable_3(keys: &[Key]) -> i32 {
    let mut set = HashSet::new();
    seek(keys, 0, 3, &mut set);
    set.iter().sum()
}

fn parse(repr: &str) -> Key {
    let chs = repr.chars().collect::<Vec<_>>();
    let p = |digit| (digit as u8 - b'0').into();
    match chs[..] {
        ['[', digit, ']'] => Append(p(digit)),
        ['[', '*', digit, ']'] => Mul(p(digit)),
        ['[', '/', digit, ']'] => Div(p(digit)),
        ['[', dig1, '-', '>', dig2, ']'] => Replace(dig1, dig2),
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
    assert_eq!(operate(Replace('1', '8'), 101), 808);
    assert_eq!(operate(Replace('0', '8'), 0), 8);
    assert_eq!(operate(Oct, 123), 173);
    assert_eq!(operate(Oct, 173), 255);
    assert_eq!(operate(Bksp, 26), 2);
    assert_eq!(operate(Bksp, 2), 0);
    assert_eq!(operate(Bksp, 0), 0);
    println!("{:?}", every_reachable_3(&keys));
}
