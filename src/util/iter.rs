pub fn product_of_first(n: usize, nums: impl Iterator<Item = i32>) -> anyhow::Result<i32> {
    let picked: Vec<i32> = nums.take(n).collect();
    if picked.len() < n {
        anyhow::bail!(
            "expected at least {} distinct numbers, found {}",
            n,
            picked.len()
        );
    }
    Ok(picked.iter().product())
}
