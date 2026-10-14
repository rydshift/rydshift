//! The items `rydshift.toml` sets aside for the island by name, whatever they need: a path is
//! read once, where the configuration is, and matched against the crate's items as the parts
//! it was read into.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A path to an item of a crate of the package: the crate, the modules it is in, and the item,
/// with a method named through its type.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemPath {
    pub crate_name: String,
    /// Everything after the crate, in order.
    pub segments: Vec<String>,
}

/// What `[island]` sets aside.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Forced {
    /// Functions, and methods of impls.
    pub functions: Vec<ItemPath>,
    /// Modules, whose every function and method is set aside, in the modules in them too.
    pub modules: Vec<ItemPath>,
}

impl Forced {
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty() && self.modules.is_empty()
    }

    /// What is set aside of the crate called `crate_name`.
    pub fn of_crate(&self, crate_name: &str) -> Forced {
        let own = |paths: &[ItemPath]| {
            paths
                .iter()
                .filter(|path| path.crate_name == crate_name)
                .cloned()
                .collect()
        };
        Forced {
            functions: own(&self.functions),
            modules: own(&self.modules),
        }
    }

    /// Every path, whatever it names.
    pub fn paths(&self) -> impl Iterator<Item = &ItemPath> {
        self.functions.iter().chain(&self.modules)
    }
}

/// Why text is not a path to an item.
#[derive(PartialEq, Eq, Debug)]
pub enum PathError {
    /// It names a crate and nothing in it.
    OnlyCrate,
    /// A part of it is not a name: empty, or with what a name does not have, such as the
    /// arguments of a generic type.
    NotAName(String),
}

impl fmt::Display for PathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathError::OnlyCrate => formatter.write_str("it names a crate and nothing in it"),
            PathError::NotAName(part) => write!(formatter, "`{part}` is not a name"),
        }
    }
}

/// Whether `part` is a name Rust gives an item: a letter or an underscore, then letters,
/// digits and underscores, or a raw identifier.
fn is_name(part: &str) -> bool {
    let name = part.strip_prefix("r#").unwrap_or(part);
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || first.is_alphabetic())
        && characters.all(|character| character == '_' || character.is_alphanumeric())
        && name != "_"
}

impl ItemPath {
    pub fn parse(text: &str) -> Result<ItemPath, PathError> {
        let mut parts = text.split("::");
        let crate_name = parts.next().unwrap_or_default();
        if !is_name(crate_name) {
            return Err(PathError::NotAName(crate_name.to_owned()));
        }
        let segments = parts
            .map(|part| {
                if is_name(part) {
                    Ok(part.to_owned())
                } else {
                    Err(PathError::NotAName(part.to_owned()))
                }
            })
            .collect::<Result<Vec<String>, PathError>>()?;
        if segments.is_empty() {
            return Err(PathError::OnlyCrate);
        }
        Ok(ItemPath {
            crate_name: crate_name.to_owned(),
            segments,
        })
    }
}

impl fmt::Display for ItemPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.crate_name)?;
        for segment in &self.segments {
            write!(formatter, "::{segment}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ItemPath, PathError};

    fn path(crate_name: &str, segments: &[&str]) -> ItemPath {
        ItemPath {
            crate_name: crate_name.to_owned(),
            segments: segments
                .iter()
                .map(|segment| (*segment).to_owned())
                .collect(),
        }
    }

    #[test]
    fn a_path_is_its_crate_and_each_name_after_it() {
        assert_eq!(
            ItemPath::parse("codec::tables::Table::lookup"),
            Ok(path("codec", &["tables", "Table", "lookup"]))
        );
        assert_eq!(
            ItemPath::parse("codec::r#match"),
            Ok(path("codec", &["r#match"]))
        );
        assert_eq!(
            ItemPath::parse("codec::_private::\u{e9}t\u{e9}"),
            Ok(path("codec", &["_private", "\u{e9}t\u{e9}"]))
        );
        assert_eq!(
            path("codec", &["tables", "decode"]).to_string(),
            "codec::tables::decode"
        );
    }

    #[test]
    fn what_is_no_path_to_an_item_is_refused() {
        assert_eq!(ItemPath::parse("codec"), Err(PathError::OnlyCrate));
        assert_eq!(
            ItemPath::parse("codec::Table<u8>::lookup"),
            Err(PathError::NotAName("Table<u8>".to_owned()))
        );
        assert_eq!(
            ItemPath::parse("codec::::decode"),
            Err(PathError::NotAName(String::new()))
        );
        assert_eq!(
            ItemPath::parse("::codec::decode"),
            Err(PathError::NotAName(String::new()))
        );
        assert_eq!(
            ItemPath::parse("codec::decode "),
            Err(PathError::NotAName("decode ".to_owned()))
        );
        assert_eq!(
            ItemPath::parse("codec::9lives"),
            Err(PathError::NotAName("9lives".to_owned()))
        );
        assert_eq!(
            ItemPath::parse("codec::_"),
            Err(PathError::NotAName("_".to_owned()))
        );
    }
}
