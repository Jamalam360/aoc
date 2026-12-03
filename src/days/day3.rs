fn parse_grid(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect()
}

pub mod part1 {
    use super::parse_grid;

    fn row_tree_coords(grid: &[Vec<bool>]) -> impl Iterator<Item = Vec<usize>> {
        grid.iter().map(|r| {
            r.iter()
                .enumerate()
                .filter_map(|(i, &t)| t.then_some(i))
                .collect()
        })
    }

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let grid = parse_grid(&input);
        let mut squares = 0;

        for (r, row) in row_tree_coords(&grid).enumerate() {
            for (i, &left) in row.iter().enumerate() {
                for &right in &row[i + 1..] {
                    let len = right - left;
                    if grid.get(r + len).is_some_and(|g| g[left] && g[right]) {
                        squares += 1;
                    }
                }
            }
        }

        Ok(squares)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(3, solution, 343);
    }
}

pub mod part2 {
    use super::parse_grid;

    fn tree_coords(grid: &[Vec<bool>]) -> impl Iterator<Item = (i32, i32)> {
        grid.iter().enumerate().flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, &t)| t.then_some((r as i32, c as i32)))
        })
    }

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let grid = parse_grid(&input);
        let trees = tree_coords(&grid).collect::<Vec<_>>();
        let mut count = 0;

        let is_tree = |r: i32, c: i32| {
            usize::try_from(r)
                .ok()
                .zip(usize::try_from(c).ok())
                .and_then(|(r, c)| grid.get(r)?.get(c).copied())
                .unwrap_or(false)
        };

        for (i, &(r1, c1)) in trees.iter().enumerate() {
            for &(r2, c2) in &trees[i + 1..] {
                if r2 == r1 || c2 < c1 {
                    continue;
                }

                let (dr, dc) = (r2 - r1, c2 - c1);
                if is_tree(r2 - dc, c2 + dr) && is_tree(r1 - dc, c1 + dr) {
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(3, solution, 1413);
    }
}
