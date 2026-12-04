use std::ops::RangeInclusive;

/// Merges overlapping or touching inclusive ranges into a sorted, disjoint
/// set. For when the ranges are too large to materialise (2025 day 5).
pub fn merge(mut ranges: Vec<RangeInclusive<u64>>) -> Vec<RangeInclusive<u64>> {
    ranges.sort_unstable_by_key(|r| (*r.start(), *r.end()));
    let mut out: Vec<RangeInclusive<u64>> = Vec::with_capacity(ranges.len());
    for r in ranges {
        match out.last_mut() {
            // `+ 1` so that 1..=3 and 4..=6 also merge: no integer sits between them.
            Some(last) if *r.start() <= last.end().saturating_add(1) => {
                if r.end() > last.end() {
                    *last = *last.start()..=*r.end();
                }
            }
            _ => out.push(r),
        }
    }
    out
}

/// Number of integers covered by a set of disjoint ranges.
pub fn total_len(ranges: &[RangeInclusive<u64>]) -> u64 {
    ranges.iter().map(|r| r.end() - r.start() + 1).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_and_adjacent() {
        let merged = merge(vec![10..=14, 3..=5, 16..=20, 12..=18, 6..=6]);
        assert_eq!(merged, [3..=6, 10..=20]);
        assert_eq!(total_len(&merged), 15);
    }
}
