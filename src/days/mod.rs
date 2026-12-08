mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

pub fn all() -> Vec<(
    fn(String) -> anyhow::Result<i32>,
    fn(String) -> anyhow::Result<i32>,
)> {
    vec![
        (day1::part1::solution, day1::part2::solution),
        (day2::part1::solution, day2::part2::solution),
        (day3::part1::solution, day3::part2::solution),
        (day4::part1::solution, day4::part2::solution),
        (day5::part1::solution, day5::part2::solution),
        (day6::part1::solution, day6::part2::solution),
        (day7::part1::solution, day7::part2::solution),
    ]
}
