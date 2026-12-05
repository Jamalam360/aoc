pub fn parse_number_list(input: &str) -> anyhow::Result<Vec<i32>> {
    input
        .lines()
        .map(|line| line.parse::<i32>().map_err(|e| anyhow::anyhow!(e)))
        .collect()
}
