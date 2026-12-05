use std::time::Duration;

pub fn run_solution<F>(day: usize, func: F) -> anyhow::Result<()>
where
    F: FnOnce(String) -> anyhow::Result<i32>,
{
    let input = get_input(day)?;
    let instant = std::time::Instant::now();
    let result = func(input);
    println!("Took {:?}", instant.elapsed());
    println!("{}", result?);
    Ok(())
}

pub fn bench_solution<F>(day: usize, func: F) -> anyhow::Result<()>
where
    F: Fn(String) -> anyhow::Result<i32>,
{
    let mut sum = Duration::new(0, 0);
    let input = get_input(day)?;

    for _ in 0..1_000 {
        let instant = std::time::Instant::now();
        let result = func(input.clone());
        sum += instant.elapsed();
        result?;
    }

    println!("Took {:?} on average", sum / 1_000);
    Ok(())
}

#[cfg(test)]
pub fn test_solution<F>(day: usize, func: F, expected: i32)
where
    F: FnOnce(String) -> anyhow::Result<i32>,
{
    let input = get_input(day).expect("could not get input");
    let result = func(input);
    assert_eq!(result.expect("could not run solution"), expected);
}

fn get_input(day: usize) -> anyhow::Result<String> {
    let input = std::fs::read_to_string(format!("inputs/{}.txt", day))?;
    Ok(input)
}
