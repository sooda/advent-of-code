use std::io::{self, BufRead};
use std::collections::HashSet;

type Map = Vec<Vec<bool>>;
type Pt = (i32, i32);
type MapSparse = HashSet<Pt>;

fn make_binmap(map: &Map) -> MapSparse {
    let sz = map.len();
    assert_eq!(map[0].len(), sz); // w == h
    map.iter().enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate()
                .filter(|&(_, &a)| a)
                .map(move |(x, _)| (x as i32, y as i32))
        })
    .collect()
}

fn count_squares<F>(map: &MapSparse, filt: F) -> usize
where F: Copy + Fn(Pt, Pt, Pt) -> bool
{
    map.iter().flat_map(|&a| {
        map.iter().filter(move |&&b| {
            filt(a, b, (b.0 - a.0, b.1 - a.1))
        })
    }).count()
}

// #..#
// ....
// ....
// #..#
fn square_count(map: &MapSparse) -> usize {
    count_squares(map, |a, b, (dx, dy)| {
        /* a is top left */
        dx > 0 && dy == 0 &&
            /* bottom row */
            map.contains(&(a.0, a.1 + dx)) && map.contains(&(b.0, b.1 + dx))
    })
}

// .#..
// ...#
// #...
// ..#.
fn square_count_rot(map: &MapSparse) -> usize {
    count_squares(map, |a, b, (dx, dy)| {
        /* a is top left */
        dx > 0 && dy >= 0 &&
            /* bottom row */
            map.contains(&(a.0 - dy, a.1 + dx)) && map.contains(&(b.0 - dy, b.1 + dx))
    })
}

fn main() {
    let map: Map = io::stdin().lock().lines()
        .map(|line| line.unwrap().chars().map(|c| c == '#').collect())
        .collect();
    let sparse = make_binmap(&map);
    println!("{:?}", square_count(&sparse));
    println!("{:?}", square_count_rot(&sparse));
}
