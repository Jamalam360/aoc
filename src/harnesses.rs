use std::time::Duration;

pub trait Answer {
    fn format(&self) -> String;
}

macro_rules! display_answer {
    ($($t:ty),*) => {$(
        impl Answer for $t {
            fn format(&self) -> String {
                self.to_string()
            }
        }
    )*};
}

display_answer!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, String, &str, char);

macro_rules! tuple_answer {
    ($($name:ident),+) => {
        impl<$($name: Answer),+> Answer for ($($name,)+) {
            #[allow(non_snake_case)]
            fn format(&self) -> String {
                let ($($name,)+) = self;
                [$($name.format()),+].join(",")
            }
        }
    };
}

tuple_answer!(A, B);
tuple_answer!(A, B, C);
tuple_answer!(A, B, C, D);

pub enum Command {
    Run,
    Bench,
}

pub fn dispatch<T: Answer>(
    day: usize,
    command: &Command,
    func: fn(String) -> anyhow::Result<T>,
) -> anyhow::Result<()> {
    match command {
        Command::Run => run_solution(day, func),
        Command::Bench => bench_solution(day, func),
    }
}

pub fn run_solution<T, F>(day: usize, func: F) -> anyhow::Result<()>
where
    T: Answer,
    F: FnOnce(String) -> anyhow::Result<T>,
{
    let input = get_input(day)?;
    let instant = std::time::Instant::now();
    let result = func(input);
    println!("Took {:?}", instant.elapsed());
    println!("{}", result?.format());
    Ok(())
}

pub fn bench_solution<T, F>(day: usize, func: F) -> anyhow::Result<()>
where
    F: Fn(String) -> anyhow::Result<T>,
{
    let mut sum = Duration::new(0, 0);
    let input = get_input(day)?;

    for _ in 0..1_000 {
        let instant = std::time::Instant::now();
        let result = std::hint::black_box(func(input.clone()));
        sum += instant.elapsed();
        result?;
    }

    println!("Took {:?} on average", sum / 1_000);
    Ok(())
}

#[cfg(test)]
pub fn test_solution<T, F>(day: usize, func: F, expected: T)
where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(String) -> anyhow::Result<T>,
{
    let input = get_input(day).expect("could not get input");
    let result = func(input);
    assert_eq!(result.expect("could not run solution"), expected);
}

fn get_input(day: usize) -> anyhow::Result<String> {
    let input = std::fs::read_to_string(format!("inputs/{}.txt", day))?;
    Ok(input)
}
