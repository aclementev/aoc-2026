use anyhow::{Context, Result, bail};

use crate::YEAR;

const BASE_URL: &str = "https://adventofcode.com";

/// AoC asks automated clients to identify themselves in the User-Agent so
/// the maintainers can get in touch if a tool misbehaves. Set
/// `AOC_USER_AGENT` to include your own contact (e.g. a repo URL).
fn user_agent() -> String {
    std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| {
        format!(
            "aoc-{YEAR}-cli/{} (personal input fetcher)",
            env!("CARGO_PKG_VERSION")
        )
    })
}

pub struct Client {
    session: String,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(session: String) -> Self {
        Client {
            session,
            agent: ureq::Agent::new_with_defaults(),
        }
    }

    fn get(&self, path: &str) -> Result<String> {
        let url = format!("{BASE_URL}/{YEAR}/{path}");
        let resp = self
            .agent
            .get(&url)
            .header("Cookie", &format!("session={}", self.session))
            .header("User-Agent", &user_agent())
            .call();
        match resp {
            Ok(mut resp) => resp
                .body_mut()
                .read_to_string()
                .with_context(|| format!("reading body of {url}")),
            // AoC answers an expired or bogus cookie with 400 (or sometimes 500)
            // rather than 401.
            Err(ureq::Error::StatusCode(400 | 401 | 500)) => {
                bail!("{url} rejected the session cookie; run `cargo aoc login` with a fresh one")
            }
            Err(ureq::Error::StatusCode(404)) => bail!("{url} returned 404: not unlocked yet?"),
            Err(e) => Err(e).with_context(|| format!("GET {url}")),
        }
    }

    pub fn input(&self, day: u8) -> Result<String> {
        self.get(&format!("day/{day}/input"))
    }

    pub fn puzzle_page(&self, day: u8) -> Result<String> {
        self.get(&format!("day/{day}"))
    }
}
