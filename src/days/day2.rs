use anyhow::Context;

const COLOURS: &str = "roygbv";

fn parse(input: &str) -> anyhow::Result<Vec<usize>> {
    input
        .trim()
        .chars()
        .map(|c| {
            COLOURS
                .find(c)
                .with_context(|| format!("unknown colour {c:?}"))
        })
        .collect()
}

fn dist(current: usize, next: usize) -> usize {
    if next <= current {
        6 - (current - next)
    } else {
        next - current
    }
}

pub mod part1 {
    use super::{dist, parse};

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let (_, total) = parse(&input)?.iter().fold((0, 0), |(cur, total), &next| {
            (next, total + dist(cur, next))
        });

        Ok(total as i32)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(2, solution, 3225);
    }
}

pub mod part2 {
    use super::{dist, parse};

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let colours = parse(&input)?;
        let mut remaining = [0usize; 6];
        for &c in &colours {
            remaining[c] += 1;
        }

        let mut current = 0;
        let mut total = 0;
        for _ in 0..colours.len() {
            let next = (0..6)
                .map(|k| (current + 6 - k) % 6)
                .find(|&c| remaining[c] > 0)
                .expect("counts match sequence length");
            remaining[next] -= 1;
            total += dist(current, next);
            current = next;
        }
        Ok(total as i32)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(2, solution, 5455);
    }
}
