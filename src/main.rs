mod days;
mod harnesses;
mod util;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let command = args
        .next()
        .ok_or_else(|| anyhow::anyhow!("Please provide a command"))?;
    let day = args
        .next()
        .ok_or_else(|| anyhow::anyhow!("Please provide a day"))?
        .parse::<usize>()?;
    let days = days::all();
    let (part_1, part_2) = if let Some(day_fn) = days.get((day - 1) as usize) {
        day_fn
    } else {
        return Err(anyhow::anyhow!("Day {} is not implemented", day));
    };

    match command.as_str() {
        "run" => {
            harnesses::run_solution(day, part_1)?;
            harnesses::run_solution(day, part_2)?;
        }
        "bench" => {
            harnesses::bench_solution(day, part_1)?;
            harnesses::bench_solution(day, part_2)?;
        }
        _ => return Err(anyhow::anyhow!("Unknown command: {}", command)),
    }

    Ok(())
}
