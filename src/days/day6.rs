use std::collections::VecDeque;

use anyhow::Context;

fn parse(input: &str) -> anyhow::Result<Vec<Vec<usize>>> {
    let mut result = Vec::new();
    fn insert(result: &mut Vec<Vec<usize>>, a: usize, b: usize) {
        let highest = a.max(b);
        if result.len() <= highest {
            result.resize(highest + 1, Vec::new())
        }

        result[a].push(b);
        result[b].push(a);
    }

    for line in input.lines() {
        let (a, bs) = line.split_once('-').context("bad line")?;
        let a = a.parse::<usize>()?;
        for b in bs.split(',') {
            insert(&mut result, a, b.parse()?);
        }
    }

    Ok(result)
}

fn bfs(adj: &[Vec<usize>], starts: &[usize]) -> Vec<Option<usize>> {
    let mut dist = vec![None; adj.len()];
    let mut todo = VecDeque::new();
    for &s in starts {
        dist[s] = Some(0);
        todo.push_back(s);
    }
    while let Some(a) = todo.pop_front() {
        let d = dist[a].unwrap();
        for &b in &adj[a] {
            if dist[b].is_none() {
                dist[b] = Some(d + 1);
                todo.push_back(b);
            }
        }
    }

    dist
}

pub mod part1 {
    use anyhow::Context;

    use super::{bfs, parse};

    pub fn solution(input: String) -> anyhow::Result<usize> {
        let adj = parse(&input)?;
        let mut boundary = Vec::new();
        for (a, bs) in adj.iter().enumerate() {
            if bs.len() < 4 && !bs.is_empty() {
                boundary.push(a);
            }
        }

        Ok(bfs(&adj, &boundary)
            .into_iter()
            .enumerate()
            .filter_map(|(i, xo)| xo.map(|x| (i, x)))
            .max_by_key(|&(_, d)| d)
            .context("finding farthest")?.0)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(6, solution, 1492);
    }
}

pub mod part2 {
    use anyhow::Context;

    use super::{bfs, parse};

    fn local(v: usize, da: &[Option<usize>], db: &[Option<usize>], n: usize) -> (i64, i64) {
        let (da, db, n) = (da[v].unwrap() as i64, db[v].unwrap() as i64, n as i64);
        ((da + n - 1 - db) / 2, (da + db - (n - 1)) / 2)
    }

    fn orient((x, y): (i64, i64), swap: bool, sx: i64, sy: i64) -> (i64, i64) {
        let (x, y) = if swap { (y, x) } else { (x, y) };
        (sx * x, sy * y)
    }

    pub fn solution(input: String) -> anyhow::Result<(i64, i64)> {
        let adj = parse(&input)?;
        let a = adj
            .iter()
            .position(|bs| bs.len() == 2)
            .context("finding first corner")?;
        let da = bfs(&adj, &[a]);
        let b = (0..adj.len())
            .filter(|&i| i != a && adj[i].len() == 2)
            .min_by_key(|&i| da[i].unwrap())
            .context("finding second corner")?;
        let db = bfs(&adj, &[b]);
        let n = da[b].context("finding dist")? + 1;

        let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

        for swap in [false, true] {
            for sx in [1, -1] {
                for sy in [1, -1] {
                    let (ox, oy) = orient(local(1, &da, &db, n), swap, sx, sy);
                    let (dx, dy) = (targets[0].1.0 - ox, targets[0].1.1 - oy);
                    let place = |v: usize| {
                        let (x, y) = orient(local(v, &da, &db, n), swap, sx, sy);
                        (x + dx, y + dy)
                    };

                    if targets.iter().all(|&(v, t)| place(v) == t) {
                        let (x, y) = place(2026);
                        return Ok((x, y));
                    }
                }
            }
        }

        anyhow::bail!("no orientation matched")
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(6, solution, (46, 48));
    }
}
