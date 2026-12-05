use std::{num::ParseIntError, str::FromStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
}

impl FromStr for Button {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "oct" => Self::Octal,
            "bksp" => Self::Divide(10),
            _ => {
                if let Some(n) = s.strip_prefix('*') {
                    Self::Multiply(n.parse()?)
                } else if let Some(n) = s.strip_prefix('/') {
                    Self::Divide(n.parse()?)
                } else if let Some((l, r)) = s.split_once("->") {
                    Self::Replace(l.parse()?, r.parse()?)
                } else {
                    Self::Append(s.parse()?)
                }
            }
        })
    }
}

fn parse(input: &str) -> Result<Vec<Button>, ParseIntError> {
    input
        .split_whitespace()
        .map(|b| b.trim_matches(['[', ']']).parse())
        .collect()
}

fn apply(value: usize, button: &Button) -> usize {
    match button {
        Button::Append(x) => value * 10 + x,
        Button::Multiply(x) => value * x,
        Button::Divide(x) => value / x,
        Button::Replace(x, y) => value
            .to_string()
            .replace(&x.to_string(), &y.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{:o}", value).parse().unwrap(),
    }
}

pub mod part1 {
    use std::collections::HashSet;

    use super::{parse, apply};

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let buttons = parse(&input)?;
        let mut current = HashSet::from([0usize]);

        for _ in 0..3 {
            current = current
                .iter()
                .flat_map(|&v| buttons.iter().map(move |&b| apply(v, &b)))
                .collect();
        }

        Ok(current.into_iter().sum::<usize>().try_into()?)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(5, solution, 26902);
    }
}

pub mod part2 {
    use super::{parse, apply};

    pub fn solution(input: String) -> anyhow::Result<i32> {
        let buttons = parse(&input)?;
        let mut seen = vec![false; 10_000];
        let mut todo = vec![0];
        seen[0] = true;

        while let Some(curr) = todo.pop() {
            for butt in &buttons {
                let next = apply(curr, butt);
                if next <= 9999 && !seen[next] {
                    seen[next] = true;
                    todo.push(next);
                }
            }
        }

        Ok((0..10_000).filter(|&v| seen[v]).sum::<usize>().try_into()?)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(5, solution, 42615836);
    }
}
