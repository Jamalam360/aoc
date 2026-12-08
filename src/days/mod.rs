use crate::harnesses::{self, Command};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

pub type Entry = fn(usize, &Command) -> anyhow::Result<()>;

macro_rules! day {
    ($d:ident) => {
        (
            |day, command| harnesses::dispatch(day, command, $d::part1::solution),
            |day, command| harnesses::dispatch(day, command, $d::part2::solution),
        )
    };
}

pub fn all() -> Vec<(Entry, Entry)> {
    vec![
        day!(day1),
        day!(day2),
        day!(day3),
        day!(day4),
        day!(day5),
        day!(day6),
        day!(day7),
    ]
}
