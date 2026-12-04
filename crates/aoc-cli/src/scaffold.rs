use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

const TEMPLATES: [(&str, &str); 3] = [
    ("Cargo.toml", include_str!("../templates/Cargo.toml.tmpl")),
    ("src/main.rs", include_str!("../templates/main.rs.tmpl")),
    ("bacon.toml", include_str!("../templates/bacon.toml.tmpl")),
];

fn render(template: &str, day: u8) -> String {
    template
        .replace("{{day02}}", &format!("{day:02}"))
        .replace("{{day}}", &day.to_string())
}

/// Creates `days/dayNN`. Refuses to touch an existing directory so a stray
/// `new` can never clobber a solution in progress.
pub fn create_day(root: &Path, day: u8) -> Result<PathBuf> {
    let dir = root.join("days").join(format!("day{day:02}"));
    if dir.exists() {
        bail!("{} already exists", dir.display());
    }
    for (rel, template) in TEMPLATES {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, render(template, day))
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(dir)
}
