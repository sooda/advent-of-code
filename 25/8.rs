use std::io::{self, BufRead};
use std::collections::HashSet;

type Point = (i64, i64, i64);

fn distance(a: Point, b: Point) -> i64 {
    // no sqrt -- just ordering required
    let d = (a.0 - b.0, a.1 - b.1, a.2 - b.2);
    d.0 * d.0 + d.1 * d.1 + d.2 * d.2
}

#[derive(Debug)]
struct DSEntry {
    parent: usize,
    size: usize,
}

struct DisjointSet(Vec<DSEntry>);

impl DisjointSet {
    fn new(n: usize) -> Self {
        let v = (0..n).map(|i| DSEntry { parent: i, size: 1 }).collect();
        DisjointSet(v)
    }

    fn find(&mut self, x: usize) -> usize {
        if self.0[x].parent == x {
            x
        } else {
            self.0[x].parent = self.find(self.0[x].parent);
            self.0[x].parent
        }
    }

    fn union(&mut self, x: usize, y: usize) {
        assert!(x != y);
        assert_eq!(self.0[x].parent, x);
        assert_eq!(self.0[y].parent, y);
        let (big, small) = if self.0[x].size > self.0[y].size {
            (x, y)
        } else {
            (y, x)
        };
        self.0[small].parent = big;
        self.0[big].size += self.0[small].size;
    }
}

fn kruskal_mst(vertices: usize, edges: &[(usize, usize)]) -> (Vec<(usize, usize)>, DisjointSet) {
    let mut forest = Vec::new();
    let mut ds = DisjointSet::new(vertices);
    for &(u, v) in edges {
        let (uu, vv) = (ds.find(u), ds.find(v));
        if uu != vv {
            forest.push((u, v));
            ds.union(uu, vv);
        }
    }
    (forest, ds)
}

fn circuit_box_edges(boxes: &[Point], pairings: usize) -> Vec<(usize, usize)> {
    let mut pairs = boxes.iter()
        .enumerate()
        .flat_map(|(i, &bi)| {
            boxes.iter()
                .enumerate()
                .skip(i + 1)
                .map(move |(j, &bj)| (distance(bi, bj), i, j))
        })
        .collect::<Vec<(i64, usize, usize)>>();
    pairs.sort_unstable();
    pairs.into_iter().take(pairings).map(|(_, i, j)| (i, j)).collect()
}

fn three_largest_mul(boxes: &[Point], pairings: usize) -> Option<i64> {
    let edges = circuit_box_edges(boxes, pairings);
    let (_f, mut ds) = kruskal_mst(boxes.len(), &edges);
    let mut trees = HashSet::new();
    for i in 0..boxes.len() {
        let root = ds.find(i);
        trees.insert((ds.0[root].size, root));
    }
    let mut sizes = trees.into_iter()
        .map(|(sz, _)| -(sz as i64))
        .collect::<Vec<_>>();
    sizes.sort_unstable();
    if sizes.len() >= 3 {
        Some(-sizes[0] * sizes[1] * sizes[2])
    } else {
        None
    }
}

fn last_connection_xs(boxes: &[Point]) -> i64 {
    let edges = circuit_box_edges(boxes, usize::MAX);
    let (f, _) = kruskal_mst(boxes.len(), &edges);
    let edge = f.last().unwrap();
    boxes[edge.0].0 * boxes[edge.1].0
}

fn parse(line: &str) -> Point {
    let mut sp = line.split(',');
    (sp.next().unwrap().parse().unwrap(),
    sp.next().unwrap().parse().unwrap(),
    sp.next().unwrap().parse().unwrap())
}

fn main() {
    let boxes = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect::<Vec<_>>();
    println!("{:?} {:?}", three_largest_mul(&boxes, 10), three_largest_mul(&boxes, 1000));
    println!("{:?}", last_connection_xs(&boxes));
}
