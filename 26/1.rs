use std::io::{self, BufRead};
use std::collections::HashMap;

fn three_most_often(ids: &[i32]) -> i32 {
    let mut map = HashMap::new();
    for i in ids {
        *map.entry(i).or_insert(0) += 1;
    }
    let mut nums = map.drain().map(|(i, n)| (n, i)).collect::<Vec<(_, _)>>();
    nums.sort_by(|a, b| b.cmp(a));

    nums[0].1 * nums[1].1 * nums[2].1
}

fn main() {
    let ids: Vec<i32> = io::stdin().lock().lines()
        .map(|line| line.unwrap().parse().unwrap())
        .collect();
    println!("{}", three_most_often(&ids));
}
