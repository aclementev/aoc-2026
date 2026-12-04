use std::collections::HashMap;

use anyhow::Result;

const DAY: u8 = 1;

fn main() -> Result<()> {
    let input = aoc_utils::input(DAY)?;
    aoc_utils::run("part 1", || part1(&input))?;
    aoc_utils::run("part 2", || part2(&input))?;
    Ok(())
}

fn part1(input: &str) -> Result<u64> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let num: u64 = line.parse()?;
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();
    assert!(pairs.len() >= 3);
    pairs.sort_unstable_by_key(|(_k, v)| -v);
    Ok(pairs[..3].iter().map(|&(k, _v)| k).product())
}

fn part2(input: &str) -> Result<u64> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let num: u64 = line.parse()?;
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();
    assert!(pairs.len() >= 3);
    pairs.sort_unstable_by_key(|&(_k, v)| v);
    Ok(pairs[..3].iter().map(|&(k, _v)| k).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample1() {
        let sample = aoc_utils::sample(DAY, 1).unwrap();
        assert_eq!(part2(&sample).unwrap(), 186276);
    }

    #[test]
    fn part2_sample1() {
        let sample = aoc_utils::sample(DAY, 1).unwrap();
        assert_eq!(part2(&sample).unwrap(), 0);
    }
}
