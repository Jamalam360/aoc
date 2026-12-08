use std::collections::HashMap;

use anyhow::Context;

#[derive(Clone, Debug)]
enum Position {
    Absolute { x: i32, y: i32 },
    Relative { from: String, x: i32, y: i32 },
    Linear { a: String, b: String },
}

fn parse_coordinates(coordinates: &str) -> anyhow::Result<(i32, i32)> {
    let (x, y) = coordinates.split_once(",").context("parsing coordinate")?;
    Ok((x.parse()?, y.parse()?))
}

fn parse(input: &str) -> anyhow::Result<HashMap<String, Vec<Position>>> {
    let mut locations = HashMap::new();

    for line in input.lines() {
        let mut parts = line.split(" ");
        let location = parts.next().context("getting location")?;
        if parts.next().context("getting 'is'")? != "is" {
            anyhow::bail!("2nd part was not 'is'");
        }

        let position = match parts.next() {
            Some("at") => {
                let (x, y) =
                    parse_coordinates(parts.next().context("parsing absolute coordinates")?)?;
                Position::Absolute { x, y }
            }
            Some("between") => {
                let a = parts
                    .next()
                    .context("parsing between position")?
                    .to_string();
                if parts.next().context("getting 'and'")? != "and" {
                    anyhow::bail!("Part was not 'and'");
                }
                let b = parts
                    .next()
                    .context("parsing between position")?
                    .to_string();
                Position::Linear { a, b }
            }
            Some(coordinate) => {
                let (x, y) = parse_coordinates(coordinate)?;
                if parts.next().context("getting 'from'")? != "from" {
                    anyhow::bail!("Part was not 'from'");
                }
                let from = parts
                    .next()
                    .context("parsing relative position")?
                    .to_string();
                Position::Relative { from, x, y }
            }
            None => anyhow::bail!("unexpected position format"),
        };

        locations
            .entry(location.to_string())
            .or_insert_with(|| Vec::new())
            .push(position);
    }

    Ok(locations)
}

pub mod part1 {
    use anyhow::Context;
    use std::collections::HashMap;

    use super::{Position, parse};

    fn position_of(
        location: &str,
        locations: &mut HashMap<String, Vec<Position>>,
    ) -> Option<(i32, i32)> {
        let (key, mut positions) = if let Some(location) = locations.remove_entry(location) {
            location
        } else {
            return None;
        };

        for (idx, pos) in positions.iter().enumerate() {
            let (x, y) = match pos {
                Position::Absolute { x, y } => (*x, *y),
                Position::Relative { from, x, y } => {
                    let (i, j) = if let Some(pos) = position_of(&from, locations) {
                        pos
                    } else {
                        continue;
                    };
                    (x + i, y + j)
                }
                Position::Linear { a, b } => {
                    let (x1, y1) = if let Some(pos) = position_of(&a, locations) {
                        pos
                    } else {
                        continue;
                    };
                    let (x2, y2) = if let Some(pos) = position_of(&b, locations) {
                        pos
                    } else {
                        continue;
                    };
                    ((x1 + x2) / 2, (y1 + y2) / 2)
                }
            };

            positions[idx] = Position::Absolute { x, y };
            locations.insert(key, positions);
            return Some((x, y));
        }

        locations.insert(key, positions);
        None
    }

    pub fn solution(input: String) -> anyhow::Result<(i32, i32)> {
        let mut locations = parse(&input)?;
        Ok(position_of("SHOVEL", &mut locations).context("finding SHOVEL")?)
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(7, solution, (18890, 14567));
    }
}

pub mod part2 {
    use std::collections::HashMap;

    use super::{Position, parse};

    pub fn solution(input: String) -> anyhow::Result<(i32, i32)> {
        let locations = parse(&input)?;

        let mut ids: HashMap<&str, usize> = HashMap::new();
        for word in input.split_whitespace() {
            if word.chars().all(|c| c.is_ascii_uppercase()) {
                let n = ids.len();
                ids.entry(word).or_insert(n);
            }
        }
        let n = ids.len();

        let mut rows: Vec<Vec<f64>> = Vec::new();
        for (name, positions) in &locations {
            for pos in positions {
                let mut row = vec![0.0; n + 2];
                match pos {
                    Position::Absolute { x, y } => {
                        row[ids[name.as_str()]] += 1.0;
                        row[n] = *x as f64;
                        row[n + 1] = *y as f64;
                    }
                    Position::Relative { from, x, y } => {
                        row[ids[name.as_str()]] += 1.0;
                        row[ids[from.as_str()]] -= 1.0;
                        row[n] = *x as f64;
                        row[n + 1] = *y as f64;
                    }
                    Position::Linear { a, b } => {
                        row[ids[name.as_str()]] += 2.0;
                        row[ids[a.as_str()]] -= 1.0;
                        row[ids[b.as_str()]] -= 1.0;
                    }
                }
                rows.push(row);
            }
        }

        let mut r = 0;
        for col in 0..n {
            let Some(p) =
                (r..rows.len()).max_by(|&i, &j| rows[i][col].abs().total_cmp(&rows[j][col].abs()))
            else {
                break;
            };

            if rows[p][col].abs() < 1e-9 {
                continue;
            }
            rows.swap(r, p);
            let pivot = rows[r].clone();
            for (i, row) in rows.iter_mut().enumerate() {
                let f = row[col] / pivot[col];
                if i != r && f != 0.0 {
                    for k in 0..n + 2 {
                        row[k] -= f * pivot[k];
                    }
                }
            }
            r += 1;
        }

        let x = ids["X"];
        let row = rows.iter().find(|row| row[x].abs() > 1e-9).unwrap();
        let (px, py) = (row[n] / row[x], row[n + 1] / row[x]);
        Ok((px.round() as i32, py.round() as i32))
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(7, solution, (10034, 12343));
    }
}
