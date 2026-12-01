mod day1;

pub fn all() -> Vec<(fn(String) -> anyhow::Result<i32>, fn(String) -> anyhow::Result<i32>)> {
    vec![
		(day1::part1::solution, day1::part2::solution)
	]
}
