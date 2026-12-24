use std::io::{self, BufRead};
use std::collections::{HashMap, VecDeque};

type Graph = HashMap::<i32, Vec<i32>>;

fn bfs(connections: &Graph, origin: i32, dest: i32)
    -> (HashMap<i32, i32>, HashMap<i32, i32>)
{
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();
    let mut parents = HashMap::new();

    queue.push_back((origin, 0));
    distances.insert(origin, 0);

    while let Some(current) = queue.pop_front() {
        let (p, dist) = current;
        if p == dest {
            break;
        }
        if let Some(neighs) = connections.get(&p) {
            for &nextpos in neighs {
                if !distances.contains_key(&nextpos) {
                    distances.insert(nextpos, dist + 1);
                    parents.insert(nextpos, p);
                    queue.push_back((nextpos, dist + 1));
                }
            }
        }
    }

    (distances, parents)
}

fn walk_back(parents: &HashMap<i32, i32>, start: i32) -> Vec<i32> {
    let mut steps = Vec::<i32>::new();
    let mut pos = start;
    steps.push(pos);
    while let Some(&next) = parents.get(&pos) {
        steps.push(next);
        pos = next;
    }
    steps.reverse();

    steps
}

fn path(connections: &Graph, origin: i32, dest: i32) -> Vec<i32> {
    let (_, parents) = bfs(connections, origin, dest);
    walk_back(&parents, dest)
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
    let [a, b, c, d] = corners[0..4] else { panic!() };
    let ab = path(&connections, a, b);
    let ac = path(&connections, a, c);
    let ad = path(&connections, a, d);
    let (near, _far) = if ab.len() == ac.len() {
        (((b, ab), (c, ac)), (d, ad))
    } else if ab.len() == ad.len() {
        (((b, ab), (d, ad)), (c, ac))
    } else if ac.len() == ad.len() {
        (((c, ac), (d, ad)), (b, ab))
    } else {
        panic!("no good corners");
    };
    let (_, surface) = near.0;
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
