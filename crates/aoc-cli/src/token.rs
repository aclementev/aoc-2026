//! The session cookie lives in the macOS login keychain.
//!
//! This shells out to `/usr/bin/security` rather than linking a keychain
//! crate. Keychain items remember which binary created them and prompt when a
//! different one reads them, and every `cargo build` produces a "different"
//! binary. Since `security` itself is the reader here, rebuilding the CLI
//! never triggers a keychain prompt.

use std::process::Command;

use anyhow::{Context, Result, bail};

const SERVICE: &str = "aoc-cli";
const ACCOUNT: &str = "session";

/// `AOC_SESSION` wins over the keychain, so CI or a one-off shell can override it.
pub fn get() -> Result<String> {
    if let Ok(v) = std::env::var("AOC_SESSION")
        && !v.trim().is_empty()
    {
        return Ok(v.trim().to_owned());
    }

    let out = Command::new("security")
        .args(["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"])
        .output()
        .context("failed to run `security`")?;
    if !out.status.success() {
        bail!("no session token found: run `cargo aoc login` (or set AOC_SESSION)");
    }
    let token = String::from_utf8(out.stdout).context("keychain item is not UTF-8")?;
    Ok(token.trim().to_owned())
}

pub fn store() -> Result<()> {
    eprintln!(
        "Paste the value of the `session` cookie from adventofcode.com\n\
         (DevTools → Application/Storage → Cookies). Input is hidden.\n"
    );
    // A trailing `-w` with no value makes `security` prompt on the terminal
    // itself, so the token never shows up in argv (visible to `ps`) or in
    // this process's memory.
    let status = Command::new("security")
        .args([
            "add-generic-password",
            "-U",
            "-s",
            SERVICE,
            "-a",
            ACCOUNT,
            "-l",
            "Advent of Code session",
            "-w",
        ])
        .status()
        .context("failed to run `security`")?;
    if !status.success() {
        bail!("`security add-generic-password` exited with {status}");
    }
    eprintln!("Stored in the login keychain as service {SERVICE:?}.");
    Ok(())
}

pub fn delete() -> Result<()> {
    let status = Command::new("security")
        .args(["delete-generic-password", "-s", SERVICE, "-a", ACCOUNT])
        .stdout(std::process::Stdio::null())
        .status()
        .context("failed to run `security`")?;
    if !status.success() {
        bail!("no stored session token to remove");
    }
    eprintln!("Removed the session token from the keychain.");
    Ok(())
}
