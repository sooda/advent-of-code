use std::io::{self, Read};
use std::ops::{Index, IndexMut};

type Data = char;
#[derive(Clone)]
struct Map(Vec<Vec<Data>>);
type Pos = (i32, i32);

impl Map {
    fn new(v: Vec<Vec<Data>>) -> Self {
        Self(v)
    }
    fn w(&self) -> i32 {
        self.0[0].len() as i32
    }
    fn h(&self) -> i32 {
        self.0.len() as i32
    }
    fn at(&self, p: Pos) -> Option<&Data> {
        if p.0 >= 0 && p.0 < self.w() && p.1 >= 0 && p.1 < self.h() {
            Some(&self.0[p.1 as usize][p.0 as usize])
        } else {
            None
        }
    }
    fn at_mut(&mut self, p: Pos) -> Option<&mut Data> {
        if p.0 >= 0 && p.0 < self.w() && p.1 >= 0 && p.1 < self.h() {
            Some(&mut self.0[p.1 as usize][p.0 as usize])
        } else {
            None
        }
    }
    fn iter(&self) -> impl Iterator<Item = (Pos, Data)> + '_ {
        self.0.iter().enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(x, &h)| ((x as i32, y as i32), h))
            })
    }
}

impl Index<Pos> for Map {
    type Output = Data;
    fn index(&self, p: Pos) -> &Self::Output {
        self.at(p).unwrap()
    }
}

impl IndexMut<Pos> for Map {
    fn index_mut(&mut self, p: Pos) -> &mut Data {
        self.at_mut(p).unwrap()
    }
}

fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}

fn pos_factor(p: Pos) -> usize {
    (1 + 1000 * p.0 + p.1) as usize
}

fn dump(map: &Map) {
    for (_y, row) in map.0.iter().enumerate() {
        for (_x, &ch) in row.iter().enumerate() {
            print!("{}", ch);
        }
        println!();
    }
    println!();
}

fn cost(trace: char, pos: Pos) -> usize {
    let c = match trace {
        '.' => 0,
        '#' => 0,
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => panic!("bad trace"),
    };
    c * pos_factor(pos)
}

fn print_time(map: &Map) -> usize {
    map.iter().map(|(p, t)| cost(t, p)).sum()
}

fn test(map: &Map, p: Pos, pattern: &str) -> bool {
    let d = [
        (-1, -1), (0, -1), (1, -1),
        (-1,  0), (0,  0), (1,  0),
        (-1,  1), (0,  1), (1,  1),
    ];
    pattern.chars()
        .zip(d.into_iter())
        .filter(|&(ch, _)| ch != '?')
        .filter(|&(_, d)| d != (0, 0)) // need to have that to zip pattern
        .all(|(ch, d)| ch == map.at(add(p, d)).copied().unwrap_or('#'))
}

fn deduce_one(map: &Map, p: Pos) -> char {
    // TODO test only one of the four mirror-equivalents now that it is rotated
    // TODO catch impossible cases? no need? input ok and no bugs
    let mut conv = Vec::new();

    // dual ends: from side to another
    let chs =    ['|',    '-',   'F',   '7',  'L',  'J'];
    // can go up from here? etc
    let ups =    [true, false, false, false, true, true];
    let downs =  [true, false, true, true, false, false];
    let lefts =  [false, true, false, true, false, true];
    let rights = [false, true, true, false, true, false];
    // if can go up, can go to these; if cannot go up, may hit any of these; etc
    let uu = "|F7"; let nuu = "-LJ#";
    let dd = "|LJ"; let ndd = "-F7#";
    let ll = "-FL"; let nll = "|7J#";
    let rr = "-7J"; let nrr = "|FL#";
    let dc = "?"; // don't care
    let each_ch = chs.iter()
        .zip(ups.iter()).zip(downs.iter())
        .zip(lefts.iter()).zip(rights.iter());
    for ((((&trace, &u), &d), &l), &r) in each_ch {
        let uplace = if u { uu } else { dc };
        let dplace = if d { dd } else { dc };
        let lplace = if l { ll } else { dc };
        let rplace = if r { rr } else { dc };

        for u in uplace.chars() {
            for d in dplace.chars() {
                for l in lplace.chars() {
                    for r in rplace.chars() {
                        let st = [
                            '?', u, '?',
                            l, trace, r,
                            '?', d, '?'
                        ];
                        conv.push(st.iter().collect::<String>());
                    }
                }
            }
        }

        // can go r: coming from right,
        // must go {left, up, down}:
        // must not go {up/down, left/down, left/up}
        /*
         * ?-?  ?J?
         * ?-J  ?--
         * ?#?  ?#?
         */
        if r {
            for r in rplace.chars() {
                for u in nuu.chars() {
                    for d in ndd.chars() {
                        let st = [
                            '?', u, '?',
                            '?', trace, r,
                            '?', d, '?'
                        ];
                        conv.push(st.iter().collect::<String>());
                    }
                }
            }
        }

        // must do up/left turn exactly because corner block
        if u && l { // this is J
            for r in nrr.chars() {
                for d in ndd.chars() {
                    let st = [
                        '?', '?', '?',
                        '?', trace, r,
                        '?', d, '?'
                    ];
                    conv.push(st.iter().collect::<String>());
                }
            }
        }
        // mirror case
        if u && r { // this is L
            for l in nll.chars() {
                for d in ndd.chars() {
                    let st = [
                        '?', '?', '?',
                        l, trace, '?',
                        '?', d, '?'
                    ];
                    conv.push(st.iter().collect::<String>());
                }
            }
        }
        // must not go left or right
        if u && d { // this is |
            for l in nll.chars() {
                for r in nrr.chars() {
                    let st = [
                        '?', '?', '?',
                        l, trace, r,
                        '?', '?', '?'
                    ];
                    conv.push(st.iter().collect::<String>());
                }
            }
        }

        // or that becomes F because coming from right and must go down
        // otherwise only L would fit and it would make an illegal dead end
        // F..
        // |F7
        // |.|
        // does this fit some of them? or too clever at this time?
    }

    for pattern in conv {
        if test(map, p, &pattern) {
            return pattern.chars().nth(4).unwrap();
        }
    }

    '.'
}

fn right(p: Pos, _w: i32, h: i32) -> Pos {
    // top row grows right, becomes left column grows up
    (p.1, h - 1 - p.0)
}

fn rotatech(ch: char) -> char {
    match ch {
        '.' => '.',
        '#' => '#',
        '|' => '-',
        '-' => '|',
        'F' => 'L',
        '7' => 'F',
        'L' => 'J',
        'J' => '7',
        _ => panic!("cannot rot"),
    }
}

fn rotatemap(map: &Map) -> Map {
    let h = map.0.len();
    let w = map.0[0].len();
    let mut next = Map::new(vec![vec!['!'; h]; w]);
    for (p, ch) in map.iter() {
        next[right(p, w as i32, h as i32)] = rotatech(ch);
    }
    next
}

fn deduce(map: &Map) -> Map {
    let mut next = map.clone();
    for (p, ch) in map.iter() {
        if ch == '.' {
            next[p] = deduce_one(&map, p);
        }
    }
    next
}

fn deduce_print_time(mut map: Map) -> usize {
    for _ in 0..99 {
        if false {
            dump(&map);
        }
        let prev = map.clone();
        let mut next = deduce(&map);
        next = deduce(&rotatemap(&next));
        next = deduce(&rotatemap(&next));
        next = deduce(&rotatemap(&next));
        next = rotatemap(&next);
        map = next;
        if map.0 == prev.0 {
            break;
        }
    }
    if false {
        dump(&map);
    }
    print_time(&map)
}

fn parse(file: &str) -> Map {
    Map::new(file
        .lines()
        .map(|l| l.chars().collect())
        .collect())
}

fn main() {
    let mut file = String::new();
    io::stdin().read_to_string(&mut file).unwrap();
    let map = parse(&file);
    assert_eq!(rotatemap(&rotatemap(&rotatemap(&rotatemap(&map)))).0, map.0);
    println!("{:?}", deduce_print_time(map));
}
