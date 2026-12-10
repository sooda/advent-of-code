use std::io::{self, Read};
use std::collections::{HashMap, VecDeque};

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

fn raw_bfs(map: &Map, origin: Vec2) -> HashMap<Vec2, BfsDistance> {
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();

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
                queue.push_back((nextpos, (dist + 1,)));
            }
        }
    }

    distances
}

fn shortest_paths_one(world: &Worldn) -> usize {
    let mut sum = 0;
    for &p in &world.players {
        let distances = raw_bfs(&world.map, p);
        let (_, (steps,)) = distances.iter()
            .find(|&(pos, _)| world.map[pos.1][pos.0] == 'S')
            .expect("shelter not reached");
        sum += steps;
    }
    sum
}

fn shortest_paths_to_shelter(worlds: &[Worldn]) -> usize {
    worlds.iter().map(shortest_paths_one).fold(1, |acc, x| acc * x)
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
}
