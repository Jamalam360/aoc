fn matches(barcode: &[u8], i: usize) -> bool {
    let mut code = barcode.to_vec();
    (i..code.len()).all(|j| {
        if code[j] == b'?' {
            code[j] = code[j - i];
        }
        code[j - i] == b'?' || code[j] == code[j - i]
    })
}

fn barcode_cost(barcode: &str) -> i32 {
    let bytes = barcode.as_bytes();
    (1..=bytes.len()).find(|&i| matches(bytes, i)).unwrap_or(0) as i32
}

pub mod part1 {
    use super::barcode_cost;

    pub fn solution(input: String) -> anyhow::Result<i32> {
        Ok(input.lines().map(barcode_cost).sum())
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(4, solution, 8221);
    }
}

pub mod part2 {
    use super::barcode_cost;

    pub fn solution(input: String) -> anyhow::Result<i32> {
        Ok(barcode_cost(&input.lines().collect::<String>()))
    }

    #[cfg(test)]
    #[test]
    fn test() {
        crate::harnesses::test_solution(4, solution, 1837);
    }
}
