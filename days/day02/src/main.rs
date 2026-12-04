use anyhow::Result;
use aoc_utils::sample;
use std::collections::HashMap;

const DAY: u8 = 2;
const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<()> {
    let input = aoc_utils::input(DAY)?;
    aoc_utils::run("part 1", || part1(&input))?;
    aoc_utils::run("part 2", || part2(&input))?;
    Ok(())
}

fn forward_distance(a: usize, b: usize) -> u64 {
    let n = PATTERN.len();
    // We never want 0 steps, in that case we want a full turn
    ((b + n - a - 1).rem_euclid(n) + 1) as u64
}

fn idx_of(color: char) -> usize {
    PATTERN
        .iter()
        .enumerate()
        .find(|&(_i, &c)| (c) == color)
        .expect("the target to be an existing character")
        .0
}

fn part1(input: &str) -> Result<u64> {
    let mut cur = 0;
    let mut moves: u64 = 0;
    for target in input.trim().chars() {
        let idx = idx_of(target);
        moves += forward_distance(cur, idx);
        cur = idx;
    }

    Ok(moves)
}

fn part2(input: &str) -> Result<u64> {
    let n = PATTERN.len();

    // We need to find the ordering of the instructions in the input that maximizes the distance
    // The simplest algorithm for this is:
    //   1. Try to go to the same color as where you are standing
    //   2. Otherwise, find the furthest color and go to it (the closest on the left)

    let mut freqs = HashMap::new();
    for target in input.trim().chars() {
        *freqs.entry(target).or_insert(0) += 1;
    }

    let mut moves = 0;
    let mut prev_idx = 0;
    let mut exploration = PATTERN.iter().copied().rev().collect::<Vec<_>>();
    exploration.rotate_right(1);
    for color in exploration.into_iter().filter(|c| freqs.contains_key(c)) {
        let color_idx = idx_of(color);
        let steps_to = forward_distance(prev_idx, color_idx);
        let extra_laps = (freqs[&color] - 1) * n as u64;
        moves += steps_to + extra_laps;
        prev_idx = color_idx;
    }

    Ok(moves)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_sample1() {
        let sample = aoc_utils::sample(DAY, 1).unwrap();
        assert_eq!(part1(&sample).unwrap(), 16);
    }

    #[test]
    fn part2_sample1() {
        let sample = aoc_utils::sample(DAY, 2).unwrap();
        assert_eq!(part2(&sample).unwrap(), 32);
    }
}
