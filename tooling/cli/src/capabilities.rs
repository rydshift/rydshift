//! What each back end is held to: the tables of `docs/capabilities/`, one row per fixture, each
//! cell what one back end is held to. The runner reads them, and runs only what they hold.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use crate::fixture_modules::fixture_modules;
use crate::suites::{Run, SUITES};

/// The directory of the tables, from the workspace root.
pub const DIRECTORY: &str = "docs/capabilities";
const README: &str = "README.md";
const HEADER: &str = "| Fixture | TypeScript | Swift | Kotlin | C# |";
const DECLARED_HEADER: &str = "| Declared | TypeScript | Swift | Kotlin | C# |";
const SEPARATOR: &str = "| --- | --- | --- | --- | --- |";
const HELD_START: &str = "<!-- capabilities: held -->";
const HELD_END: &str = "<!-- capabilities: end -->";

/// A back end's column.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Column {
    TypeScript,
    Swift,
    Kotlin,
    CSharp,
}

impl Column {
    pub const ALL: [Column; 4] = [
        Column::TypeScript,
        Column::Swift,
        Column::Kotlin,
        Column::CSharp,
    ];

    /// The column of the back end whose plugin is `rydshift-<name>`.
    pub fn of_back_end(name: &str) -> Option<Column> {
        Column::ALL
            .into_iter()
            .find(|column| column.back_end() == name)
    }

    pub fn back_end(self) -> &'static str {
        match self {
            Column::TypeScript => "typescript",
            Column::Swift => "swift",
            Column::Kotlin => "kotlin",
            Column::CSharp => "csharp",
        }
    }

    /// This column's of `cells`, which are in the tables' order.
    pub fn pick<Cell>(self, cells: &[Cell; 4]) -> &Cell {
        let [typescript, swift, kotlin, csharp] = cells;
        match self {
            Column::TypeScript => typescript,
            Column::Swift => swift,
            Column::Kotlin => kotlin,
            Column::CSharp => csharp,
        }
    }
}

/// What a back end is held to of one fixture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Every run checks it.
    Held,
    /// The back end builds it but is not checked on it.
    NotHeld,
    /// The back end does not build it.
    Inapplicable,
}

impl Status {
    fn parse(cell: &str) -> Option<Status> {
        match cell {
            "held" => Some(Status::Held),
            "not held" => Some(Status::NotHeld),
            "n/a" => Some(Status::Inapplicable),
            _ => None,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Status::Held => "held",
            Status::NotHeld => "not held",
            Status::Inapplicable => "n/a",
        }
    }
}

/// A row of a table: where it is, and each back end's status.
#[derive(Clone, Copy)]
pub struct Row<'table> {
    pub file: &'table str,
    statuses: [Status; 4],
}

impl Row<'_> {
    pub fn status(&self, column: Column) -> Status {
        *column.pick(&self.statuses)
    }
}

/// One table: its document's title, and its rows in order.
pub struct Area {
    pub title: String,
    pub file: String,
    pub keys: Vec<String>,
}

pub struct Capabilities {
    pub areas: Vec<Area>,
    rows: BTreeMap<String, (String, [Status; 4])>,
    /// The README's table of what each back end declares: per row name, each column's names.
    pub declared: BTreeMap<String, [BTreeSet<String>; 4]>,
    /// The README's summary of the tables, as it is written.
    written: String,
}

fn cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(inner.split('|').map(str::trim).collect())
}

fn read_file(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

impl Capabilities {
    /// Reads every table of `docs/capabilities/` under `root`.
    pub fn read(root: &Path) -> Result<Capabilities, String> {
        let directory = root.join(DIRECTORY);
        let mut files: Vec<String> = fs::read_dir(&directory)
            .and_then(|listing| {
                listing
                    .map(|entry| {
                        entry.map(|entry| entry.file_name().to_string_lossy().into_owned())
                    })
                    .collect::<io::Result<Vec<String>>>()
            })
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .into_iter()
            .filter(|name| name.ends_with(".md") && name != README)
            .collect();
        files.sort();
        let mut areas = Vec::new();
        let mut rows = BTreeMap::new();
        for file in files {
            let text = read_file(&directory.join(&file))?;
            let keys = Self::read_table(&text, &file, &mut rows)?;
            let title = text
                .lines()
                .next()
                .and_then(|line| line.strip_prefix("# "))
                .ok_or_else(|| format!("{DIRECTORY}/{file} does not open with its title"))?
                .to_owned();
            areas.push(Area { title, file, keys });
        }
        areas.sort_by(|left, right| left.title.cmp(&right.title));
        let readme = read_file(&directory.join(README))?;
        let declared = read_declared(&readme)?;
        let written = written_summary(&readme)?;
        Ok(Capabilities {
            areas,
            rows,
            declared,
            written,
        })
    }

    fn read_table(
        text: &str,
        file: &str,
        rows: &mut BTreeMap<String, (String, [Status; 4])>,
    ) -> Result<Vec<String>, String> {
        let mut lines = text.lines().skip_while(|line| *line != HEADER);
        if lines.next().is_none() {
            return Err(format!("{DIRECTORY}/{file} has no table headed `{HEADER}`"));
        }
        if lines.next() != Some(SEPARATOR) {
            return Err(format!(
                "{DIRECTORY}/{file}: the table's header is not followed by `{SEPARATOR}`"
            ));
        }
        let mut keys = Vec::new();
        for line in lines.take_while(|line| line.starts_with('|')) {
            let parsed = cells(line).and_then(|cells| match cells.as_slice() {
                [key, typescript, swift, kotlin, csharp] => Some((
                    key.strip_prefix('`')?.strip_suffix('`')?.to_owned(),
                    [
                        Status::parse(typescript)?,
                        Status::parse(swift)?,
                        Status::parse(kotlin)?,
                        Status::parse(csharp)?,
                    ],
                )),
                _ => None,
            });
            let Some((key, statuses)) = parsed else {
                return Err(format!(
                    "{DIRECTORY}/{file}: `{line}` is not a fixture in backquotes followed by four of `held`, `not held` and `n/a`"
                ));
            };
            if rows
                .insert(key.clone(), (file.to_owned(), statuses))
                .is_some()
            {
                return Err(format!("`{key}` has two rows in {DIRECTORY}"));
            }
            keys.push(key);
        }
        Ok(keys)
    }

    /// The row of `key`, or `None` when it has none.
    pub fn row(&self, key: &str) -> Option<Row<'_>> {
        let (file, statuses) = self.rows.get(key)?;
        Some(Row {
            file,
            statuses: *statuses,
        })
    }

    /// What is wrong between the rows and `inventory`, every fixture of the tree, with `others`
    /// the fixtures only the runner knows: those must have rows, and rows name nothing else; and
    /// whether the README's summary is what the rows add up to. Without `others`, rows of
    /// published builds and projects are not checked.
    pub fn problems(
        &self,
        inventory: &BTreeSet<String>,
        others: Option<&BTreeSet<String>>,
    ) -> Vec<String> {
        let missing = inventory
            .iter()
            .chain(others.into_iter().flatten())
            .filter(|key| !self.rows.contains_key(*key))
            .map(|key| {
                format!("`{key}` has no row in {DIRECTORY}: add one that says what each back end is held to")
            });
        let stale = self
            .rows
            .keys()
            .filter(|key| !inventory.contains(*key))
            .filter(|key| match others {
                Some(others) => !others.contains(*key),
                None => !(key.ends_with("::published") || key.starts_with("project::")),
            })
            .map(|key| format!("`{key}` has a row in {DIRECTORY} but is no fixture"));
        let summary = self.summary();
        let unsummed = (self.written != summary).then(|| {
            format!("the summary of {DIRECTORY}/{README} is not what its tables add up to, which is:\n\n{summary}\n")
        });
        missing.chain(stale).chain(unsummed).collect()
    }

    /// The summary table of the README: per area, how many of what each back end builds it is
    /// held to.
    fn summary(&self) -> String {
        let count = |keys: &mut dyn Iterator<Item = &String>, column: Column| {
            let (held, applicable) = keys
                .filter_map(|key| self.rows.get(key))
                .map(|(_, statuses)| column.pick(statuses))
                .fold(
                    (0_usize, 0_usize),
                    |(held, applicable), status| match status {
                        Status::Held => (held.saturating_add(1), applicable.saturating_add(1)),
                        Status::NotHeld => (held, applicable.saturating_add(1)),
                        Status::Inapplicable => (held, applicable),
                    },
                );
            if applicable == 0 {
                Status::Inapplicable.text().to_owned()
            } else {
                format!("{held} of {applicable}")
            }
        };
        let mut lines = vec![
            "| Area | TypeScript | Swift | Kotlin | C# |".to_owned(),
            SEPARATOR.to_owned(),
        ];
        for area in &self.areas {
            let columns: Vec<String> = Column::ALL
                .into_iter()
                .map(|column| count(&mut area.keys.iter(), column))
                .collect();
            lines.push(format!(
                "| [{}]({}) | {} |",
                area.title,
                area.file,
                columns.join(" | ")
            ));
        }
        let totals: Vec<String> = Column::ALL
            .into_iter()
            .map(|column| count(&mut self.rows.keys(), column))
            .collect();
        lines.push(format!("| Total | {} |", totals.join(" | ")));
        lines.join("\n")
    }
}

/// The summary table `readme` holds between its markers.
fn written_summary(readme: &str) -> Result<String, String> {
    let (_, after) = readme
        .split_once(HELD_START)
        .ok_or_else(|| format!("{DIRECTORY}/{README} has no `{HELD_START}`"))?;
    let (summary, _) = after
        .split_once(HELD_END)
        .ok_or_else(|| format!("{DIRECTORY}/{README} has no `{HELD_END}`"))?;
    Ok(summary.trim().to_owned())
}

fn read_declared(readme: &str) -> Result<BTreeMap<String, [BTreeSet<String>; 4]>, String> {
    let mut lines = readme.lines().skip_while(|line| *line != DECLARED_HEADER);
    if lines.next().is_none() || lines.next() != Some(SEPARATOR) {
        return Err(format!(
            "{DIRECTORY}/{README} has no table headed `{DECLARED_HEADER}`"
        ));
    }
    let names = |cell: &str| -> BTreeSet<String> {
        if cell == "none" {
            return BTreeSet::new();
        }
        cell.split(',').map(|name| name.trim().to_owned()).collect()
    };
    lines
        .take_while(|line| line.starts_with('|'))
        .map(|line| match cells(line).as_deref() {
            Some([row, typescript, swift, kotlin, csharp]) => Ok((
                (*row).to_owned(),
                [
                    names(typescript),
                    names(swift),
                    names(kotlin),
                    names(csharp),
                ],
            )),
            _ => Err(format!(
                "{DIRECTORY}/{README}: `{line}` is not a row of what each back end declares"
            )),
        })
        .collect()
}

/// Every fixture of the tree under `root` the tables must have a row of: each suite's modules
/// and binaries, each reject fixture and each layout crate.
pub fn inventory(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut keys = BTreeSet::new();
    for suite in SUITES {
        let directory = root.join(suite.directory);
        if suite.run != Run::Binaries {
            let lib = directory.join("src/lib.rs");
            let source = read_file(&lib)?;
            let modules = fixture_modules(&source, &lib).map_err(|error| {
                format!("cannot read the modules of {}: {error}", lib.display())
            })?;
            keys.extend(
                modules
                    .into_iter()
                    .map(|module| format!("{}::{module}", suite.package)),
            );
        }
        let binaries = directory.join("src/bin");
        keys.extend(
            listed(&binaries, false)?
                .into_iter()
                .map(|binary| format!("{}::bin::{binary}", suite.package)),
        );
    }
    let fail = root.join("tooling/fixtures/fail");
    keys.extend(
        listed(&fail, true)?
            .into_iter()
            .map(|name| format!("fail::{name}")),
    );
    let crates = root.join("tooling/fixtures/crates");
    keys.extend(
        listed(&crates, true)?
            .into_iter()
            .map(|name| format!("crates::{name}")),
    );
    Ok(keys)
}

/// The names of the `.rs` files of `directory`, and with `packages` of the packages in it; none
/// when there is no such directory.
fn listed(directory: &Path, packages: bool) -> Result<Vec<String>, String> {
    let listing = match fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot list {}: {error}", directory.display())),
    };
    let mut names = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        let is_source = path.extension().is_some_and(|extension| extension == "rs");
        let is_package = packages && path.join("Cargo.toml").is_file();
        if let Some(stem) = path.file_stem().filter(|_| is_source || is_package) {
            names.push(stem.to_string_lossy().into_owned());
        }
    }
    Ok(names)
}
