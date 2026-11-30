//! The one version of everything published: where it is written, and what writes it. What a
//! generated manifest names is the crates' own, which they are built with.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

/// A released version.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for Version {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let mut parts = text.split('.').map(str::parse::<u64>);
        if let (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        {
            return Ok(Self {
                major,
                minor,
                patch,
            });
        }
        Err(format!("`{text}` is no version: major.minor.patch"))
    }
}

/// A place the version is written: after the one `before` of `file`, to the next quote.
struct Place {
    file: &'static str,
    before: &'static str,
}

const PLACES: [Place; 6] = [
    Place {
        file: "Cargo.toml",
        before: "[workspace.package]\nversion = \"",
    },
    Place {
        file: "Cargo.toml",
        before: "rydshift_ir = { path = \"rydshift_ir\", version = \"=",
    },
    Place {
        file: "Cargo.toml",
        before: "rydshift_island = { path = \"rydshift_island\", version = \"=",
    },
    Place {
        file: "pixi.toml",
        before: "\nversion = \"",
    },
    Place {
        file: "mirror/typescript/package.json",
        before: "\n\t\"version\": \"",
    },
    Place {
        file: "mirror/typescript/jsr.json",
        before: "\n\t\"version\": \"",
    },
];

impl Place {
    /// `text` around the version written in it here: what is before it, it, and what is after.
    fn parts<'text>(
        &self,
        text: &'text str,
    ) -> Result<(&'text str, &'text str, &'text str), String> {
        let missing = || format!("{} has no one version after {:?}", self.file, self.before);
        let mut found = text.match_indices(self.before);
        let (Some((index, matched)), None) = (found.next(), found.next()) else {
            return Err(missing());
        };
        let start = index.saturating_add(matched.len());
        let (before, rest) = text.split_at_checked(start).ok_or_else(missing)?;
        let length = rest.find('"').ok_or_else(missing)?;
        let (version, after) = rest.split_at_checked(length).ok_or_else(missing)?;
        Ok((before, version, after))
    }
}

fn read(root: &Path, file: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(file)).map_err(|error| format!("cannot read {file}: {error}"))
}

/// The version written in each place, by its file.
pub fn written(root: &Path) -> Result<Vec<(&'static str, Version)>, String> {
    PLACES
        .iter()
        .map(|place| {
            let text = read(root, place.file)?;
            let (_, version, _) = place.parts(&text)?;
            Ok((place.file, version.parse()?))
        })
        .collect()
}

/// Writes `version` in every place, once each has been read and changed.
pub fn write(root: &Path, version: Version) -> Result<(), String> {
    let mut files: BTreeMap<&str, String> = BTreeMap::new();
    for place in &PLACES {
        let text = match files.remove(place.file) {
            Some(text) => text,
            None => read(root, place.file)?,
        };
        let (before, _, after) = place.parts(&text)?;
        files.insert(place.file, format!("{before}{version}{after}"));
    }
    for (file, text) in files {
        std::fs::write(root.join(file), text)
            .map_err(|error| format!("cannot write {file}: {error}"))?;
    }
    Ok(())
}
