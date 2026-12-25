use std::io::{self, BufRead};
use std::collections::{HashMap, VecDeque};

type Graph = HashMap::<i32, Vec<i32>>;

fn path_to_corner(connections: &Graph, mut pos: i32) -> Vec<i32> {
    let mut prev = pos;
    let mut path = Vec::new();
    path.push(pos);
    loop {
        let (next, count) = connections[&pos].iter()
            .map(|&n| (n, connections[&n].len()))
            .find(|&(n, c)| n != prev && c <= 3)
            .expect("edge not ok?");
        prev = pos;
        pos = next;
        path.push(pos);
        if count == 2 {
            break;
        }
    }
    path
}

fn erase(g: &mut Graph, a: i32) {
    let bs = g.remove(&a).expect("nothing to remove");
    for b in bs {
        let bbs = g.get_mut(&b).expect("bidir links broken");
        let i = bbs.iter().position(|&q| q == a).expect("bidir links broken");
        bbs.remove(i);
    }
}

fn peek_surface(g: &Graph, path: &[i32]) -> Vec<i32> {
    // 123 into 01230
    let row = std::iter::once(0)
        .chain(path.iter().copied())
        .chain(std::iter::once(0));
    // 012, 123, 230
    let triplets = row.clone().zip(row.clone().skip(1)).zip(row.skip(2));
    triplets.map(|((prev, cur), next)| {
        g[&cur].iter()
            .copied()
            .find(|&n| n != prev && n != next)
            .unwrap() // always one other exactly
    }).collect()
}

fn peel(g: &mut Graph, path: &[i32]) {
    for &a in path {
        erase(g, a);
    }
}

fn gridize(spec: &[(i32, Vec<i32>)]) -> Vec<Vec<i32>> {
    let mut connections = Graph::new(); // both dirs included
    for (l, rs) in spec {
        for r in rs {
            connections.entry(*l).or_insert(Vec::new()).push(*r);
            connections.entry(*r).or_insert(Vec::new()).push(*l);
        }
    }
    let corners: Vec<i32> = connections.iter()
        .filter(|&(_, rs)| rs.len() == 2)
        .map(|(&l, _)| l)
        .collect();
    assert_eq!(corners.len(), 4);
    let surface = path_to_corner(&connections, corners[0]);
    let sz = surface.len(); // guaranteed odd; spec says there's a midpoint
    let mut cells = Vec::new();

    cells.push(surface);
    for _y in 1..sz {
        let surface = &cells.last().unwrap();
        let next_surface = peek_surface(&connections, surface);
        peel(&mut connections, surface);
        cells.push(next_surface);
    }
    cells
}

fn middle(cells: &[Vec<i32>]) -> i32 {
    let sz = cells.len();
    cells[sz / 2][sz / 2]
}

type Pos = (i32, i32);

fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}

fn neg(a: Pos) -> Pos {
    (-a.0, -a.1)
}

fn sub(a: Pos, b: Pos) -> Pos {
    add(a, neg(b))
}

fn right(p: Pos) -> Pos {
    (-p.1, p.0)
}

fn transform(xmirror: i32, rotations: i32, p: Pos) -> Pos {
    let mut p = (xmirror * p.0, p.1);
    for _ in 0..rotations {
        p = right(p);
    }
    p
}

fn coordinates(cells: &[Vec<i32>], want: i32) -> Option<Pos> {
    let position = |p: i32| {
        cells.iter().enumerate().flat_map(|(y, row)| {
            row.iter().enumerate().map(move |(x, q)| (x, y, *q))
        }).find(|&(_, _, q)| q == p).map(|(x, y, _)| (x as i32, y as i32))
    };
    position(want).map(|w| {
        let nativep = [(47, 30), (29, 59), (56, 35)];
        let netp = [position(1).unwrap(), position(2).unwrap(), position(3).unwrap()];
        let nativev = [sub(nativep[1], nativep[0]), sub(nativep[2], nativep[0])];
        let netv = [sub(netp[1], netp[0]), sub(netp[2], netp[0])];
        let (xmirror, rots) = [-1, 1].into_iter()
            .flat_map(|xm| [0, 1, 2, 3].into_iter().map(move |r| (xm, r)))
            .find(|&(xmirror, rots)| {
                nativev.iter()
                    .zip(netv.iter())
                    .all(|(&na, &ne)| {
                        transform(xmirror, rots, ne) == na
                    })
            })
            .expect("impossible transform");
        let netw = sub(w, netp[0]);
        add(nativep[0], transform(xmirror, rots, netw))
    })
}

fn parse(line: &str) -> (i32, Vec<i32>) {
    let mut sp = line.split('-');
    let a = sp.next().unwrap().parse().unwrap();
    let bsp = sp.next().unwrap().split(',');
    let bs = bsp.map(|b| b.parse().unwrap()).collect();
    (a, bs)
}

fn main() {
    let lights: Vec<_> = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect();
    let grid = gridize(&lights);
    println!("{}", middle(&grid));
    println!("{:?}", coordinates(&grid, 2026));
}
