use anyhow::{Context, Result, bail, ensure};
use jiff::Timestamp;
use jiff::civil::date;
use jiff::tz::{TimeZone, offset};

use crate::YEAR;

/// Puzzles unlock at midnight US Eastern. December is always EST (UTC-5), so
/// a fixed offset is exact and avoids depending on the tz database.
fn aoc_tz() -> TimeZone {
    TimeZone::fixed(offset(-5))
}

/// The explicit day if given, otherwise today's puzzle while the event runs.
pub fn resolve_day(day: Option<u8>) -> Result<u8> {
    let day = match day {
        Some(d) => d,
        None => {
            let now = Timestamp::now().to_zoned_datetime(aoc_tz());
            if now.year() != YEAR || now.month() != 12 {
                bail!("it's not December {YEAR} in AoC time; pass a day explicitly");
            }
            now.day() as u8
        }
    };
    ensure!((1..=25).contains(&day), "day must be between 1 and 25, got {day}");
    Ok(day)
}

/// Refuses to hit the server for a puzzle that isn't out yet: AoC asks that
/// tools don't hammer the endpoints ahead of the unlock.
pub fn ensure_unlocked(day: u8) -> Result<()> {
    let unlock = date(YEAR, 12, day as i8)
        .at(0, 0, 0, 0)
        .to_zoned_datetime(aoc_tz())
        .context("building unlock time")?
        .timestamp();
    let remaining = unlock.as_second() - Timestamp::now().as_second();
    if remaining > 0 {
        let (h, m, s) = (remaining / 3600, remaining / 60 % 60, remaining % 60);
        bail!("day {day} unlocks in {h}h {m:02}m {s:02}s");
    }
    Ok(())
}

/// Pulls the first `<pre><code>` block out of a puzzle page. That's almost
/// always the example input, but not always, so the caller prints it for a
/// quick eyeball.
pub fn first_example(html: &str) -> Option<String> {
    const OPEN: &str = "<pre><code>";
    const CLOSE: &str = "</code></pre>";
    let start = html.find(OPEN)? + OPEN.len();
    let len = html[start..].find(CLOSE)?;
    Some(unescape_html(&strip_tags(&html[start..start + len])))
}

/// Examples highlight bits with `<em>`, which must go before the text is usable.
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn unescape_html(s: &str) -> String {
    // `&amp;` goes last so "&amp;lt;" decodes to "&lt;", not "<".
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_first_example() {
        let html = "<p>For example:</p>\n<pre><code>1 &lt; <em>2</em>\n3 &amp;&amp; 4\n</code></pre>\
                    <pre><code>second</code></pre>";
        assert_eq!(first_example(html).as_deref(), Some("1 < 2\n3 && 4\n"));
    }

    #[test]
    fn no_example() {
        assert_eq!(first_example("<p>nothing</p>"), None);
    }

    #[test]
    fn rejects_bad_days() {
        assert!(resolve_day(Some(0)).is_err());
        assert!(resolve_day(Some(26)).is_err());
        assert_eq!(resolve_day(Some(7)).unwrap(), 7);
    }

    #[test]
    fn day_one_is_unlocked() {
        assert!(ensure_unlocked(1).is_ok());
    }
}

