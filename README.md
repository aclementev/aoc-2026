# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Layout

```
crates/aoc-utils   shared helpers (input loading, parsing, Grid/Pos/Dir, graph search, ranges, math)
crates/aoc-cli     the `aoc` CLI: login, fetch, new, open
days/dayNN         one binary package per day
data/dayNN         input.txt (git-ignored) and sampleN.txt
```

`days/*` is globbed in the workspace `Cargo.toml`, so new days need no manual registration.

## Setup

Store your session cookie once (taken from the browser's DevTools → Cookies → `session`):

```sh
cargo aoc login
```

It goes into the macOS login keychain under service `aoc-cli`. `AOC_SESSION` in the
environment overrides it. Set `AOC_USER_AGENT` to put your contact info in requests, as
AoC asks of automated tools.

## Daily flow

```sh
cargo aoc new            # today's day; or `cargo aoc new 7`
cd days/day07 && bacon   # tests on save; press `r` to run on the real input
```

`new` scaffolds `days/dayNN`, downloads `input.txt`, and saves the first example block from
the puzzle page as `sample1.txt`. That heuristic is usually right, so eyeball it. Add
`sample2.txt` etc. by hand and load them with `aoc_utils::sample(DAY, 2)`.

Other commands:

```sh
cargo aoc fetch [day] [--force]   # (re)download data for an existing day
cargo aoc open [day]              # open the puzzle in the browser
cargo run --release -p day07      # run from anywhere
```

The CLI refuses to request a puzzle before it unlocks (midnight EST) and never re-downloads
an input that's already on disk unless `--force` is given.
