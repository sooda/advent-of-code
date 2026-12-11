use std::io::{self, Read};
use std::collections::{HashMap, VecDeque, BinaryHeap};
use std::cmp::Reverse;

type Map = Vec<Vec<char>>;

#[derive(Debug, Clone)]
struct Worldn {
    map: Map,
    // actually robots but copypasta
    // Player origin is replaced with '.', coordinate stored separately for easier printing
    players: Vec<(usize, usize)>,
}

type BfsDistance = (usize,);
type Vec2 = (usize, usize);

fn raw_bfs(map: &Map, origin: Vec2) -> (HashMap<Vec2, BfsDistance>, HashMap<Vec2, Vec2>) {
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();
    let mut parents = HashMap::new();

    queue.push_back((origin, (0,)));
    distances.insert(origin, (0,));

    while let Some(current) = queue.pop_front() {
        let ((xi, yi), (dist,)) = current;
        // other ends of the graph "edge" from (xi, yi)
        // note that the outermost tiles are always wall so these won't overflow
        let steps = [
            (xi - 1, yi),
            (xi + 1, yi),
            (xi, yi - 1),
            (xi, yi + 1)
        ];
        for nextpos in steps.into_iter() {
            let unknown = !distances.contains_key(&nextpos);
            let tile = map[nextpos.1][nextpos.0];
            let open = tile != '#';
            if unknown && open {
                distances.insert(nextpos, (dist + 1,));
                parents.insert(nextpos, (xi, yi));
                queue.push_back((nextpos, (dist + 1,)));
            }
        }
    }

    (distances, parents)
}

fn shortest_paths_one(world: &Worldn) -> usize {
    let mut sum = 0;
    for &p in &world.players {
        let (distances, _) = raw_bfs(&world.map, p);
        let (_, (steps,)) = distances.iter()
            .find(|&(pos, _)| world.map[pos.1][pos.0] == 'S')
            .expect("shelter not reached");
        sum += steps;
    }
    sum
}

// 1. get best path for each player
// 2. try alternating steps, so that each step gets at least one player closer to goal
// 3. also, maybe it only makes sense to alternate moves after the moving player has reached a
//    turn: do long runs of UUU/DDD/LLL/RRR to save effort in that aliasing state space?
//    however the example even doesn't do this with the first single D
// hmm, following just that path did not quite work? okay but not the best

fn seek2(distancess: &[HashMap<Vec2, BfsDistance>], edgess: &[HashMap<Vec2, Vec2>], _paths: &[Vec<Vec2>], world: &Worldn, plrs: &[Vec2]) -> usize {
    // TODO collect path for demo. include in dist map?
    let mut heap: BinaryHeap<(Reverse<usize>, Reverse<usize>, Vec<Vec2>)> = BinaryHeap::new();
    let mut distances: HashMap::<Vec<Vec2>, usize> = HashMap::new();

    let heuristic = |plrs: &[Vec2]| -> usize {
        // max is still cheapest possible overall
        plrs.iter().zip(distancess.iter()).map(|(np, ds)| ds[np].0).max().unwrap()
    };

    let goalpos = |plrs: &[Vec2]| plrs.iter().all(|p| world.map[p.1][p.0] == 'S');

    distances.insert(plrs.to_vec(), 0);
    heap.push((Reverse(heuristic(&plrs)), Reverse(0), plrs.to_vec()));

    while let Some(current) = heap.pop() {
        let (Reverse(_heur_i), Reverse(dist_i), plrs_i) = current;

        if goalpos(&plrs_i) { // or if heur_i == 0
            return dist_i;
        }

        for p in 0..plrs_i.len() {
            // try best shot of this player in this tile
            if world.map[plrs_i[p].1][plrs_i[p].0] == 'S' {
                continue;
            }
            let babystep = edgess[p][&plrs_i[p]];
            let _d = (babystep.0 - plrs_i[p].0, babystep.1 - plrs_i[p].1);
            // or not, just all of them, and trust the heuristic
            for d in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)]
            {
                let mut nextplrs = plrs_i.clone();
                for p in 0..plrs_i.len() {
                    let ne = (nextplrs[p].0 + d.0 as usize, nextplrs[p].1 + d.1 as usize);
                    if world.map[ne.1][ne.0] != '#' {
                        nextplrs[p] = ne;
                    }
                }
                let dist_j = dist_i + 1;
                let heur_j = dist_j + heuristic(&nextplrs);

                let old_dist = distances.get(&nextplrs).copied().unwrap_or(usize::MAX);
                let should_visit = dist_j < old_dist;
                if !should_visit {
                    // println!("no");
                } else {
                    heap.push((Reverse(heur_j), Reverse(dist_j), nextplrs.clone()));
                    distances.insert(nextplrs.clone(), dist_j);
                }
            }
        }
    }
    panic!("no goal");
}

fn shortest_broadcast_one(world: &Worldn) -> usize {
    let mut shelters = Vec::new();
    for (y, row) in world.map.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if *col == 'S' {
                shelters.push((x, y));
            }
        }
    }

    let mut dmaps = Vec::new();
    let mut emaps = Vec::new();
    for &s in &shelters {
        let (distances, edges) = raw_bfs(&world.map, s);
        dmaps.push(distances);
        emaps.push(edges);
    }

    let mut paths = Vec::new();
    for (i, &p) in world.players.iter().enumerate() {
        let mut v = Vec::new();
        let mut po = p;
        while world.map[po.1][po.0] != 'S' {
            v.push(po);
            po = emaps[i][&po];
        }
        v.push(po);
        paths.push(v);
    }

    seek2(&dmaps, &emaps, &paths, world, &world.players)
}

fn shortest_paths_to_shelter(worlds: &[Worldn]) -> usize {
    worlds.iter().map(shortest_paths_one).fold(1, |acc, x| acc * x)
}

fn shortest_broadcast_to_shelter(worlds: &[Worldn]) -> usize {
    worlds.iter().map(shortest_broadcast_one).fold(1, |acc, x| acc * x)
}

fn parse_world(mut map: Vec<Vec<char>>) -> Worldn {
    let mut players = Vec::new();
    for (y, row) in map.iter_mut().enumerate() {
        for (x, col) in row.iter_mut().enumerate() {
            if *col == '@' {
                *col = '.';
                players.push((x, y));
            }
        }
    }
    Worldn { map, players }
}

fn main() {
    let mut file = String::new();
    io::stdin().read_to_string(&mut file).unwrap();
    let worlds = file.split("\n\n")
        .map(|s| parse_world(s.lines()
                             .map(|l| l.chars().collect())
                             .collect()))
        .collect::<Vec<Worldn>>();

    println!("{}", shortest_paths_to_shelter(&worlds));
    println!("{}", shortest_broadcast_to_shelter(&worlds));
}
