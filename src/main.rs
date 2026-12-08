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

    let command = match command.as_str() {
        "run" => harnesses::Command::Run,
        "bench" => harnesses::Command::Bench,
        _ => return Err(anyhow::anyhow!("Unknown command: {}", command)),
    };

    part_1(day, &command)?;
    part_2(day, &command)?;

    Ok(())
}
