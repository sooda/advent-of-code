use std::io::{self, BufRead};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Reverse;
use std::iter;

type Pos = u32;

// pose to cost
type Distances = HashMap<Pos, usize>;
// backwards to start
type Edges = HashMap<Pos, HashSet<Pos>>;

fn dijkstra(buttons: &[u32], start: Pos) -> (Distances, Edges) {
    let mut heap: BinaryHeap::<(Reverse<usize>, Pos)> = BinaryHeap::new(); // dist, pose
    let mut distances = Distances::new();
    let mut edges = Edges::new();
    heap.push((Reverse(0), start));
    distances.insert(start, 0);

    while let Some(current) = heap.pop() {
        let (Reverse(dist_i), pi) = current;

        let mut run = |pj: Pos, dist: usize| {
            if dist < *distances.get(&pj).unwrap_or(&std::usize::MAX) {
                heap.push((Reverse(dist), pj));
                distances.insert(pj, dist);
                edges.entry(pj).or_insert(HashSet::new()).insert(pi);
            }
        };

        for &button in buttons {
            run(pi ^ button, dist_i + 1);
        }
    }
    (distances, edges)
}

fn fewest_button_presses(lights: u32, buttons: &[u32]) -> usize {
    let (distances, _edges) = dijkstra(buttons, 0);
    *distances.get(&lights).expect("button sequence not found")
}

fn button_presses_summed(light_manual: &[(u32, Vec<u32>, Vec<u32>)]) -> usize {
    light_manual.iter().map(|l| fewest_button_presses(l.0, &l.1)).sum()
}

fn printgauss(matrix: &Vec<Vec<f32>>) {
    for r in matrix {
        for c in r {
            print!(" {:3}", c);
        }
        println!();
    }
}

// TODO copy_from_slice style range assignment and range operators, or use a proper library

fn dot(q: &[f32], w: &[f32]) -> f32 {
    assert_eq!(q.len(), w.len());
    q.iter().zip(w.iter()).map(|(&ai, &xi)| ai * xi).sum::<f32>()
}

fn matmul(a: &Vec<Vec<f32>>, x: &Vec<f32>) -> Vec<f32> {
    a.iter().map(|row| dot(row, x)).collect()
}

fn valid_state(x: &[f32], original: &Vec<Vec<f32>>) -> bool {
    if x.iter().any(|&q| q < -0.001) {
        // lower bound: must be positive
        false
    } else if x.iter().any(|&q| (q - q.round()).abs() > 0.001) {
        // must be integers
        false
    } else if x.iter().enumerate().any(|(i, &xn)| {
            let limit = original.iter()
                .filter(|row| row[i] > 0.0)
                .map(|row| row.last().unwrap().round() as i32)
                .min().expect("wtf this button does not contribute to output?");
            xn.round() as i32 > limit}) {
        // upper bound: at most the pushes for lowest joltage
        // perhaps not necessary? whole system bounded by positivity? just sanity check?
        false
    } else {
        true
    }
}

fn minimize(matrix: &Vec<Vec<f32>>, original: &Vec<Vec<f32>>, mut x: Vec<f32>, ix: usize) -> Option<(usize, Vec<f32>)> {
    let cols = matrix[0].len();
    let equations = matrix.iter().enumerate().filter(|&(i, r)| r[i].abs() > 0.0001).count(); // how many diagonals nonzero
    let variables = cols - 1;
    if ix == variables {
        //    a   b   c   d   e   f
        //    1   0   0   0   1   1 214
        // matrix diagonals have 1s now, collect vars by subtracting extras
        let xbegin = matrix.iter().take(equations).map(|r| {
            let extra_data = dot(&r[..variables], &x); // x is [0 0 .. 0 0 ? .. ?]
            r.last().unwrap() - extra_data
        }).collect::<Vec<_>>();
        x[0..equations].copy_from_slice(&xbegin);

        if !valid_state(&x, original) {
            return None;
        }

        // XXX incorporate into xbegin somehow or not? same thing for 0*normalstuff + rest = C
        //   1   0   0   1   0  -1   2
        //   0   1   0   0   0   1   5
        //   0   0   1   1   0  -1   1
        //   0   0   0   0   1   1   3
        //   a   b   c   d   e   f
        //                   e + f = 3
        let extra_vars_match = matrix.iter()
            .skip(equations)
            .map(|r| {
                let extra_data = dot(&r[..variables], &x);
                r.last().unwrap() - extra_data
            })
            .all(|xn| xn.abs() < 0.0001); // remaining only about error
        if !extra_vars_match {
            return None;
        }

        Some((x.iter().sum::<f32>().round() as usize, x))
    } else {
        let limit = original.iter()
            .filter(|row| row[ix] > 0.0)
            .map(|row| row.last().unwrap().round() as i32)
            .min().expect("zero column? here?");
        (0..=limit).filter_map(|n| {
            let mut x2 = x.clone();
            x2[ix] = n as f32;
            minimize(matrix, original, x2, ix + 1)
        }).min_by_key(|(n, _v)| *n)
    }
}

fn solvematrix2(matrix: Vec<Vec<f32>>, original: Vec<Vec<f32>>) -> Vec<f32> {
    let rows = matrix.len();
    let cols = matrix[0].len();
    let equations = rows;
    let variables = cols - 1;
    if equations >= variables {
        let x = matrix.iter().map(|r| *r.last().unwrap()).collect::<Vec<_>>();
        let n = x.iter().sum::<f32>();
        println!("overdetermined or exact, ready at {:3.20} with {:?}", n, x);
        let a_deaug = original.iter().map(|row| row[0..row.len() - 1].to_vec()).collect::<Vec<_>>();
        let ax = matmul(&a_deaug, &x);
        println!("Aorigx: {:?} is gaussed {:?}", ax, x.iter().sum::<f32>());
        assert_eq!(ax.len(), original.len());
        let b = original.iter().map(|r| *r.last().unwrap()).collect::<Vec<_>>();
        println!("diff: {}", ax.iter().zip(b.iter()).map(|(av, bv)| (av - bv).abs()).sum::<f32>());
        assert!(valid_state(&x, &original));
        x
    } else {
        let equations = matrix.iter().enumerate().filter(|&(i, r)| r[i].abs() > 0.0001).count(); // how many diagonals nonzero
        // last line(s) of equations can be all zeros until unknowns
        let extra_vars = variables - equations;
        // rows: per-joltage equations
        // cols: per-button contributions
        println!("{extra_vars} extra");

        // from this:
        // post norm have:
        //    1   0   0   1   0  -1   2
        //    0   1   0   0   0   1   5
        //    0   0   1   1   0  -1   1
        //    0   0   0   0   1   1   3
        // 3 extra
        // to this: swap first missing with first having. no need to swap cells at the right? just
        // x becomes different wrt original, need to swap original's cols as well. also may need to
        // re-gauss this.
        // post norm have:
        //    1   0   0   0   1  -1   2
        //    0   1   0   0   0   1   5
        //    0   0   1   0   1  -1   1
        //    0   0   0   1   0   1   3
        // 2 extra
        //
        //--
        //
        // post norm have:
        //    1   0   1   0   0   2
        //    0   1  -1   0   0   5
        //    0   0   0   1   0   5
        //    0   0   0   0   1   0
        //    0   0   0   0   0   0
        // 3 extra
        // into:
        //    1   0   0   1   0   2
        //    0   1   0  -1   0   5
        //    0   0   1   0   0   5
        //    0   0   0   0   1   0
        //    0   0   0   0   0   0
        // into:
        //    1   0   0   0   1   2
        //    0   1   0   0  -1   5
        //    0   0   1   0   0   5
        //    0   0   0   1   0   0
        //    0   0   0   0   0   0

        // in matlab we'd build a permutation matrix and mul both with it
        let (matrix, original) = permute(matrix, original);

        println!("REGAUSS");
        printgauss(&matrix);
        // might only need backsubst and normalize though
        let matrix = normalize(backsubst(rungauss(matrix)));
        println!("DONE");
        let equations = matrix.iter().enumerate().filter(|&(i, r)| r[i].abs() > 0.0001).count(); // how many diagonals nonzero
        // last line(s) of equations can be all zeros until unknowns
        let extra_vars = variables - equations;
        // rows: per-joltage equations
        // cols: per-button contributions
        println!("REDUCED {extra_vars} extra");

        // minimize L1(x) for A*x=b, A left of original, b last col of original
        // x is bounded by x_i >= 0, A(x_i) <= b. less than upper bound if none else does it
        // length of x is cols of A
        let x = (0..variables).map(|_| 0.0).collect::<Vec<_>>();
        let min = minimize(&matrix, &original, x.clone(), equations);
        let min = if let Some(min) = min {
            min
        } else {
            println!("no solution?? FIXME gaussed failed");
            (42424242, x)
        };
        println!("final minimized {:?}", min);
        let x = min.1;
        println!("here matrix again:");
        printgauss(&matrix);
        println!("here original again:");
        printgauss(&original);

        let a_deaug = matrix.iter().map(|row| row[0..row.len() - 1].to_vec()).collect::<Vec<_>>();
        let ax = matmul(&a_deaug, &x);
        println!("Ax: {:?}", ax);

        let a_deaug = original.iter().map(|row| row[0..row.len() - 1].to_vec()).collect::<Vec<_>>();
        let ax = matmul(&a_deaug, &x);
        println!("Aorigx: {:?} is gaussed {:?} min {:?}", ax, x.iter().sum::<f32>(), min.0);
        assert_eq!(ax.len(), original.len());
        let b = original.iter().map(|r| *r.last().unwrap()).collect::<Vec<_>>();
        println!("diff: {}", ax.iter().zip(b.iter()).map(|(av, bv)| (av - bv).abs()).sum::<f32>());
        println!("diff of gauss: {}", x.iter().sum::<f32>() - min.0 as f32);
        assert!(valid_state(&x, &original));
        x
    }
}

fn solvematrix(mut matrix: Vec<Vec<f32>>, original: Vec<Vec<f32>>) -> Vec<f32> {
    if matrix.last().unwrap().iter().all(|&n| n < 0.0001) {
        // linear combinations eliminated go to the bottom
        matrix.pop(); // no need to touch original; column size matters only
        solvematrix(matrix, original)
    } else {
        solvematrix2(matrix, original)
    }
}

fn normalize(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    for row in 0..rows {
        let pos = matrix[row].iter().position(|v| v.abs() > 0.0001);
        if let Some(col) = pos {
            let factor = 1.0 / matrix[row][col];
            for v in &mut matrix[row][col..] {
                *v *= factor;
            }
        }
    }
    matrix
}

fn backsubst(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    let cols = matrix[0].len();
    for row in (1..rows).rev() {
        if let Some(col) = matrix[row].iter().position(|&v| v.abs() > 0.0001) {
            let (upper, lower) = matrix.split_at_mut(row);
            for u in upper {
                let factor = u[col] / lower[0][col];
                for (yv, rv) in u[0..cols].iter_mut().zip(lower[0].iter()) {
                    *yv -= factor * rv;
                }
            }
        }
    }
    matrix
}

// Ax=b, matrix is [A b], seeking x
fn rungauss(mut matrix: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let rows = matrix.len();
    let cols = matrix[0].len() - 1; // cols of A only
    let mut row = 0;
    for col in 0..cols {
        let best_row = (row..rows)
            .rev() // max_by_key returns last so simplify a bit
            .map(|y| (y, matrix[y][col]))
            .max_by_key(|&(_, m)| (m.abs() * 100000.0) as i32)
            .unwrap().0;
        if matrix[best_row][col].abs() > 0.0001 {
            if best_row != row {
                let (top, bot) = matrix.split_at_mut(best_row);
                std::mem::swap(&mut top[row], &mut bot[0]);
            }

            let (upper, lower) = matrix.split_at_mut(row + 1);
            for l in lower {
                let factor = l[col] / upper[row][col];
                for (yv, rv) in l[col..].iter_mut().zip(upper[row][col..].iter()) {
                    *yv -= factor * rv;
                }
            }

            row += 1;
            if row == rows {
                break;
            }
        }
    }
    println!("result is");
    printgauss(&matrix);
    println!();
    matrix
}

// 0 1 2 3 4 5
//   a     b
fn swap_cols(matrix: &mut Vec<Vec<f32>>, a: usize, b: usize) {
    for row in matrix {
        let tmp = row[a];
        row[a] = row[b];
        row[b] = tmp;
        //let (l, r) = row.split_at_mut(a.min(b));
        //std::mem::swap(&mut l.last_mut().unwrap(), &mut r.first_mut().unwrap());
    }
}

fn permute(mut matrix: Vec<Vec<f32>>, mut original: Vec<Vec<f32>>) -> (Vec<Vec<f32>>, Vec<Vec<f32>>) {
    println!("permute()");
    printgauss(&matrix);
    println!();
    printgauss(&original);
    let rows = matrix.len();
    let cols = matrix[0].len() - 1; // cols of A only
    let mut col = 0;
    for row in 0..rows {
        // just nonzero, not just biggest that may be rightmost?
        /*
        let best_col = (col..cols)
            .rev() // max_by_key returns last so simplify a bit
            .map(|x| (x, matrix[row][x]))
            .max_by_key(|&(_, m)| (m.abs() * 100000.0) as i32)
            .unwrap().0;
            */
        let best_col = (col..cols)
            .find(|&x| matrix[row][x].abs() > 0.001);

        if let Some(best_col) = best_col {
            if best_col != col {
                swap_cols(&mut matrix, col, best_col);
                swap_cols(&mut original, col, best_col);
            }
            col += 1;
            if col == cols {
                println!("jazz2 music2 stops for narrow matrix??");
                break;
            }
        }
    }
    (matrix, original)
}

fn gauss(buttons: &[u32], joltage_required: &[u32]) -> Vec<f32> {
    //        a   b     c   d     e     f      x y z w
    // [.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
    //
    //     +   +   +   + e + f = 3
    //     + b +   +   +   + f = 5
    //     +   + c + d + e +   = 4
    //   a + b +   + d +   +   = 7
    // matrix[row r, col c] = joltage r contribution of button c
    // rows: per-joltage equations
    // cols: per-button contributions
    let matrix: Vec<Vec<_>> = joltage_required.iter()
        .enumerate()
        .map(|(ji, &jolts)| {
            buttons.iter()
                .map(|b| ((b & 1 << ji) != 0) as i32 as f32)
                .chain(iter::once(jolts as f32))
                .collect()
        }).collect();
    printgauss(&matrix);
    let g = matrix.clone();
    solvematrix(normalize(backsubst(rungauss(g))), matrix)
}

fn cool_joltage(buttons: &[u32], joltage_required: &[u32], mem: &mut HashMap<Vec<u32>, usize>) -> usize {
    if joltage_required.iter().all(|&j| j == 0) {
        0
    } else if let Some(&v) = mem.get(joltage_required) {
        v
    } else {
        // build a desired parity pattern like in part a: each odd set
        let lsb_lights = joltage_required.iter()
            .enumerate()
            .map(|(i, &j)| ((j & 1) as u32) << i)
            .sum::<u32>();
        let mut minbut = 999999;
        // try each possible combination and take the best
        'outer: for attempt in 0u32..(1<<buttons.len()) {
            // "attempt" button state bitmask, collect result of pushing
            let pattern = buttons.iter()
                .enumerate()
                .filter(|(i, _)| (attempt & (1 << i)) != 0)
                .fold(0, |acc, (_, b)| acc ^ b);
            if pattern == lsb_lights {
                // apply effect of pushes to joltages for recursion
                let mut nextjolt = joltage_required.iter().copied().collect::<Vec<_>>();
                for (_i, btn) in buttons.iter()
                    .enumerate()
                    .filter(|(i, _)| (attempt & (1 << i)) != 0)
                {
                    let mut light_i = 0;
                    let mut btn = *btn;
                    while btn > 0 {
                        if btn & 1 != 0 {
                            if nextjolt[light_i] == 0 {
                                // cannot reach, fail
                                continue 'outer;
                            }
                            nextjolt[light_i] -= 1;
                        }
                        light_i += 1;
                        btn >>= 1;
                    }
                }
                // now they're all odd, next step is reachable by doing the best thing twice
                for jt in &mut nextjolt { *jt /= 2; }
                // find the best thing to do twice
                let m = attempt.count_ones() as usize + 2 * cool_joltage(buttons, &nextjolt, mem);
                minbut = minbut.min(m);
            }
        }
        mem.insert(joltage_required.to_vec(), minbut);
        minbut
    }
}

fn fewest_button_presses_joltage(buttons: &[u32], joltage_required: &[u32]) -> usize {
    let x = gauss(buttons, joltage_required);
    let n = x.iter().sum::<f32>().round() as usize;
    let m = cool_joltage(buttons, joltage_required, &mut HashMap::new());
    println!("gaussed {n} cool_joltage {m}");
    assert_eq!(n, m);
    println!("gaussed {n}");
    return n;
}

fn button_presses_joltage_summed(light_manual: &[(u32, Vec<u32>, Vec<u32>)]) -> usize {
    light_manual.iter().map(|l| fewest_button_presses_joltage(&l.1, &l.2)).sum()
}

// [.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
fn parse(line: &str) -> (u32, Vec<u32>, Vec<u32>) {
    let (_, lights) = line.split_once('[').unwrap();
    let (lights, rest) = lights.split_once("] ").unwrap();
    let (buttons, joltages) = rest.rsplit_once(' ').unwrap();
    let lights = lights.chars().enumerate().fold(0, |acc, (i, x)| match x {
        '.' => acc,
        '#' => acc | (1 << i),
        _ => panic!("bad input"),
    });
    let buttons = buttons.split(' ')
        .map(|button| {
            button.strip_prefix('(').unwrap()
                .strip_suffix(')').unwrap()
                .split(',')
                .map(|num| num.parse::<u32>().unwrap())
                .fold(0, |acc, num| acc | (1 << num))
        }).collect();
    let joltages = joltages.strip_prefix('{').unwrap()
                .strip_suffix('}').unwrap()
                .split(',')
                .map(|j| j.parse().unwrap())
                .collect();
    (lights, buttons, joltages)
}

fn main() {
    let light_manual = io::stdin().lock().lines()
        .map(|line| parse(&line.unwrap()))
        .collect::<Vec<_>>();
    println!("{}", button_presses_summed(&light_manual));
    println!("{}", button_presses_joltage_summed(&light_manual));
}
