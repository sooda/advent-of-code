use std::io::{self, Read};
use std::collections::{HashMap, VecDeque, BinaryHeap};
use std::cmp::Reverse;

type Map = Vec<Vec<char>>;

type BfsDistance = usize;
type Vec2 = (usize, usize);

fn dump(map: &Map) {
    for (_, row) in map.iter().enumerate() {
        for (_, col) in row.iter().enumerate() {
            print!("{}", col);
        }
        println!();
    }
}

fn raw_bfs(map: &Map, origin: Vec2) -> (HashMap<Vec2, BfsDistance>, HashMap<Vec2, Vec2>) {
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();
    let mut parents = HashMap::new();

    queue.push_back((origin, 0));
    distances.insert(origin, 0);

    while let Some(current) = queue.pop_front() {
        let ((xi, yi), dist) = current;
        // other ends of the graph "edge" from (xi, yi)
        let steps = [
            (xi - 1, yi),
            (xi + 1, yi),
            (xi, yi - 1),
            (xi, yi + 1)
        ];
        for nextpos in steps.into_iter() {
            let unknown = !distances.contains_key(&nextpos);
            let tile = map.get(nextpos.1)
                .map(|row| row.get(nextpos.0).copied().unwrap_or('#'))
                .unwrap_or('#');
            let open = tile != '#';
            if unknown && open {
                distances.insert(nextpos, dist + 1);
                parents.insert(nextpos, (xi, yi));
                queue.push_back((nextpos, dist + 1));
            }
        }
    }

    (distances, parents)
}

// left top right bottom
type EdgeResult = [Option<usize>; 4];
type EdgeResults = [EdgeResult; 4];

fn seek_onelevel(map: &Map, begin: Vec2, begindir: usize, paths: &HashMap<char, EdgeResults>) -> HashMap::<(Vec2, usize), usize> {
    let w = map[0].len();
    let h = map.len();
    let mut heap: BinaryHeap<(Reverse<usize>, Reverse<usize>, (Vec2, usize))> = BinaryHeap::new(); // heuristic, dist, (pos, entering node idx)
    // pose includes entering node idx
    let mut distances: HashMap::<(Vec2, usize), usize> = HashMap::new();

    // must never overestimate
    let heuristic = |_: (Vec2, usize)| -> usize {
        0 // TODO but not useful?
    };

    distances.insert((begin, begindir), 0);
    heap.push((Reverse(heuristic((begin, begindir))), Reverse(0), (begin, begindir)));

    while let Some(current) = heap.pop() {
        let (Reverse(_heur_i), Reverse(dist_i), (pos_i, node_i)) = current;

        let tile_i = map[pos_i.1][pos_i.0];

        let mut try_visit = |pose_j, edgecost, go| {
            let dist_j = dist_i + edgecost;
            let heur_j = dist_j;// + heuristic((pos_i, node_i));

            let old_dist = distances.get(&pose_j).copied().unwrap_or(usize::MAX);
            if dist_j < old_dist {
                if go {
                    heap.push((Reverse(heur_j), Reverse(dist_j), pose_j));
                }
                distances.insert(pose_j, dist_j);
            }
        };

        let dirs = [(-1isize, 0isize), (0, -1), (1, 0), (0, 1)];

        // left top right bottom
        for (exit_id, d) in dirs.iter().enumerate() {
            // move within tile first...
            if let Some(tilepath) = paths[&tile_i][node_i][exit_id] {
                let pos_j = (pos_i.0 + d.0 as usize, pos_i.1 + d.1 as usize);
                let tile_j = map.get(pos_j.1)
                    .and_then(|row| row.get(pos_j.0).copied())
                    .unwrap_or('#');
                if tile_j != '#' {
                    // then step into neighboring tile, if exists
                    let node_j = (exit_id + 2) % 4;
                    try_visit((pos_j, node_j), tilepath + 1, true);
                    // that's an unnecessary "transit node", only mark it visited so the neigbor
                    // doesn't try to jump back, but don't traverse
                    try_visit((pos_i, exit_id), tilepath, false);
                } else {
                    // or just step within this tile for outermost edge
                    try_visit((pos_i, exit_id), tilepath, true);
                }
            }
        }
    }

    if false {
        println!("{:?}", distances);
        let endcost = |pos: Vec2, exitdir: usize| {
            distances.get(&(pos, exitdir))
        };
        println!("\nleft");
        for y in 0..h {
            println!("{:?}", endcost((0, y), 0));
        }
        println!("\ntop");
        for x in 0..w {
            println!("{:?}", endcost((x, 0), 1));
        }
        println!("\nright");
        for y in 0..h {
            println!("{:?}", endcost((w-1, y), 2));
        }
        println!("\nbottom");
        for x in 0..w {
            println!("{:?}", endcost((x, h-1), 3));
        }
    }
    distances
}


fn shortest_way_across(ws: &Workshop) -> usize {
    let sz = {
        let tmpmap: &Map = ws.recursive_rooms.values().next().unwrap();
        let w = tmpmap[0].len();
        let h = tmpmap.len();
        assert_eq!(w, h);
        w
    };
    let ledge = (0,      sz / 2);
    let tedge = (sz / 2,      0);
    let redge = (sz - 1, sz / 2);
    let bedge = (sz / 2, sz - 1);

    let edge_bfs = |map: &Map, start: Vec2| -> EdgeResult {
        let (dists, _) = raw_bfs(map, start);
        [dists.get(&ledge).copied(),
        dists.get(&tedge).copied(),
        dists.get(&redge).copied(),
        dists.get(&bedge).copied()]
    };

    let edgedists = |_: char, map: &Map| -> EdgeResults {
        let ldists = edge_bfs(map, ledge);
        let tdists = edge_bfs(map, tedge);
        let rdists = edge_bfs(map, redge);
        let bdists = edge_bfs(map, bedge);
        [ldists, tdists, rdists, bdists]
    };
    type EdgesMap = HashMap<char, EdgeResults>;
    // "path" is actually short for "path length", could be "dist" too
    let mundane_paths: EdgesMap = ws.mundane_rooms.iter()
        .map(|(ch, map)| (*ch, edgedists(*ch, map)))
        .collect::<HashMap<char, EdgeResults>>();
    // use as mundane_paths[&ch][enterdir][exitdir] for dist within tile between edges

    let edge_dijk = |map: &Map, start: Vec2, startdir: usize, paths: &EdgesMap| -> EdgeResult {
        if false {
            println!("seek start {:?}", start);
            dump(map);
        }
        let distances: HashMap::<(Vec2, usize), usize> = seek_onelevel(map, start, startdir, paths);
        let endcost = |pos: Vec2, exitdir: usize| {
            distances.get(&(pos, exitdir)).copied()
        };
        [endcost(ledge, 0), endcost(tedge, 1), endcost(redge, 2), endcost(bedge, 3)]
    };
    let edgedists_recu = |ch: char, map: &Map, paths: &EdgesMap| {
        if false {
            println!("DO {:?}", ch);
            dump(&map);
        }
        // valid gates only ever at middle pos even in recursive mode, others not useful
        let ldists = edge_dijk(&map, ledge, 0, &paths);
        let tdists = edge_dijk(&map, tedge, 1, &paths);
        let rdists = edge_dijk(&map, redge, 2, &paths);
        let bdists = edge_dijk(&map, bedge, 3, &paths);
        if false {
            println!("RESULT {:?} = {:?}", ch, [ldists, tdists, rdists, bdists]);
        }
        [ldists, tdists, rdists, bdists]
    };

    let mut prevlevel_paths = mundane_paths;
    for _ in 0..9 {
        let next_paths = ws.recursive_rooms.iter()
            .map(|(ch, map)| (*ch, edgedists_recu(*ch, map, &prevlevel_paths)))
            .collect::<EdgesMap>();
        prevlevel_paths = next_paths;
    }

    return prevlevel_paths[&'T'][0][2].expect("top level map impossible");
}

struct Workshop {
    recursive_rooms: HashMap<char, Map>,
    mundane_rooms: HashMap<char, Map>,
}


// Room "t":
//
// t9
// 9t
//
// ##
// ##
//
//
// Room "9":
//
// 92
// tt
//
// ##
// ##

fn parse_rooms(file: &str) -> Workshop {
    let mut recursive_rooms = HashMap::new();
    let mut mundane_rooms = HashMap::new();
    for roomspec in file.split("\n\n\n") {
        let mut parts = roomspec.split("\n\n");
        let name = parts.next().unwrap(); // Room "X":
        let ch = name.split('"')
            .nth(1).unwrap()
            .chars().next().unwrap();
        let recu = parts.next().unwrap()
            .lines()
            .map(|l| l.chars().collect())
            .collect();
        let munda = parts.next().unwrap()
            .lines()
            .map(|l| l.chars().collect())
            .collect();
        recursive_rooms.insert(ch, recu);
        mundane_rooms.insert(ch, munda);
    }
    Workshop { recursive_rooms, mundane_rooms }
}

fn main() {
    let mut file = String::new();
    io::stdin().read_to_string(&mut file).unwrap();
    let workshop = parse_rooms(&file);

    println!("{}", shortest_way_across(&workshop));
}
