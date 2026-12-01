use crate::util::parse_number_list;
use std::collections::HashMap;

fn build_buckets(input: &str) -> anyhow::Result<Vec<Vec<i32>>> {
    let nums = parse_number_list(input)?;
    let mut map = HashMap::new();

    for &num in &nums {
        map.entry(num).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut buckets = vec![Vec::new(); nums.len() + 1];
    for (key, frequency) in map {
        buckets[frequency].push(key);
    }

    Ok(buckets)
}

pub mod part1 {
    use super::build_buckets;
    use crate::util::product_of_first;

    pub fn solution(input: String) -> anyhow::Result<i32> {
        product_of_first(3, build_buckets(&input)?.into_iter().rev().flatten())
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(1, solution, 43117448);
    }
}

pub mod part2 {
    use super::build_buckets;
    use crate::util::product_of_first;

    pub fn solution(input: String) -> anyhow::Result<i32> {
        product_of_first(3, build_buckets(&input)?.into_iter().flatten())
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(1, solution, 9623400);
    }
}
