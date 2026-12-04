use std::fmt::Debug;
use std::str::FromStr;

use anyhow::{Context, Result, anyhow};

/// Trimmed, non-empty lines.
pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|l| !l.is_empty())
}

/// Sections separated by blank lines, e.g. "rules\n\nupdates".
pub fn blocks(input: &str) -> impl Iterator<Item = &str> {
    input
        .trim()
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty())
}

/// Parses every non-empty line with `FromStr`, reporting which line failed.
pub fn parse_lines<T>(input: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: Debug,
{
    lines(input)
        .enumerate()
        .map(|(i, line)| {
            line.parse()
                .map_err(|e| anyhow!("line {}: {line:?}: {e:?}", i + 1))
        })
        .collect()
}

/// `split_once` that errors instead of returning `None`.
pub fn split_pair<'a>(s: &'a str, sep: &str) -> Result<(&'a str, &'a str)> {
    s.split_once(sep)
        .with_context(|| format!("expected {sep:?} in {s:?}"))
}

/// Splits on `sep` and parses both halves, e.g. `parse_pair::<u64, u64>("3-7", "-")`.
pub fn parse_pair<A, B>(s: &str, sep: &str) -> Result<(A, B)>
where
    A: FromStr,
    A::Err: std::error::Error + Send + Sync + 'static,
    B: FromStr,
    B::Err: std::error::Error + Send + Sync + 'static,
{
    let (a, b) = split_pair(s, sep)?;
    Ok((a.trim().parse()?, b.trim().parse()?))
}

/// Single decimal digits of a string, ignoring anything that isn't one.
pub fn digits(s: &str) -> Vec<u8> {
    s.bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect()
}

/// Pulls every integer out of free-form text, ignoring everything else.
///
/// `"Button A: X+94, Y-34"` and `"p=0,4 v=3,-3"` are the kind of lines this
/// is for: you stop caring about the exact format and just grab the numbers.
pub fn ints<T>(s: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    // TODO(alvaro): implement. The interesting decision is what a '-' means.
    todo!("ints({s:?})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_skips_blank_and_trims() {
        let got: Vec<_> = lines("  a \n\n b\n").collect();
        assert_eq!(got, ["a", "b"]);
    }

    #[test]
    fn blocks_split_on_blank_lines() {
        let got: Vec<_> = blocks("a\nb\n\nc\n").collect();
        assert_eq!(got, ["a\nb", "c"]);
    }

    #[test]
    fn parse_pair_works() {
        let (a, b): (u32, i64) = parse_pair("12 x -3", "x").unwrap();
        assert_eq!((a, b), (12, -3));
    }

    #[test]
    fn digits_ignores_non_digits() {
        assert_eq!(digits("9a8\n7"), [9, 8, 7]);
    }

    #[test]
    fn ints_plain() {
        assert_eq!(ints::<u64>("Button A: X+94, Y+34"), [94, 34]);
        assert_eq!(ints::<i64>("p=0,4 v=3,-3"), [0, 4, 3, -3]);
        assert_eq!(ints::<u32>("no numbers here"), Vec::<u32>::new());
    }
}
