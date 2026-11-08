//! Covers: fixtures::program_types.
//! Types as a program's vocabulary: a newtype with `Deref`, `Add`, `Mul` by a number, `Display`,
//! `From`, `TryFrom` and `FromStr`; a request whose state is a phantom type parameter, so only a
//! request with a URL can be sent; a builder whose `build` fails on what is missing; derived
//! orderings of structs and enums sorted and zipped into a map; a derived `Hash` key; struct
//! update syntax from `Default`; and copies beside clones.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, Deref, Mul};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Meters(i32);

impl Deref for Meters {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.0
    }
}

impl Add for Meters {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Mul<i32> for Meters {
    type Output = Self;

    fn mul(self, factor: i32) -> Self {
        Self(self.0 * factor)
    }
}

impl fmt::Display for Meters {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}m", self.0)
    }
}

impl From<i32> for Meters {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl TryFrom<i64> for Meters {
    type Error = &'static str;

    fn try_from(value: i64) -> Result<Self, &'static str> {
        i32::try_from(value)
            .map(Self)
            .map_err(|_| "distance out of range")
    }
}

impl FromStr for Meters {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let number = text
            .strip_suffix('m')
            .ok_or_else(|| "missing m suffix".to_owned())?;
        number
            .parse::<i32>()
            .map(Self)
            .map_err(|error| error.to_string())
    }
}

struct NoUrl;
struct HasUrl;

struct Request<State> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    state: PhantomData<State>,
}

impl Request<NoUrl> {
    fn new() -> Self {
        Self {
            url: None,
            headers: Vec::new(),
            state: PhantomData,
        }
    }

    fn url(self, url: &str) -> Request<HasUrl> {
        Request {
            url: Some(url.to_owned()),
            headers: self.headers,
            state: PhantomData,
        }
    }
}

impl<State> Request<State> {
    fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
}

impl Request<HasUrl> {
    fn send(self) -> String {
        format!("{} {:?}", self.url.unwrap_or_default(), self.headers)
    }
}

#[derive(Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub retries: u8,
}

#[derive(Default)]
struct ConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
    retries: u8,
}

impl ConfigBuilder {
    fn host(mut self, host: &str) -> Self {
        self.host = Some(host.to_owned());
        self
    }

    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    fn retries(mut self, retries: u8) -> Self {
        self.retries = retries;
        self
    }

    fn build(self) -> Result<Config, &'static str> {
        Ok(Config {
            host: self.host.ok_or("host is required")?,
            port: self.port.ok_or("port is required")?,
            retries: self.retries,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Version {
    major: u8,
    minor: u8,
    patch: u8,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Stability {
    Experimental,
    Stable,
    Deprecated,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct UserKey {
    tenant: String,
    id: u32,
}

#[derive(Debug)]
pub struct Settings {
    pub theme: String,
    pub page_size: usize,
    pub alerts: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "light".to_owned(),
            page_size: 20,
            alerts: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, Debug)]
struct Label(String);

pub fn main() {
    let distance = Meters::from(7) + Meters(5) * 3;
    println!(
        "{distance} {} {:?}",
        *distance,
        ["42m", "-7m", "oops", "8"].map(str::parse::<Meters>)
    );
    println!(
        "{:?} {:?}",
        Meters::try_from(120_i64),
        Meters::try_from(i64::MAX)
    );
    println!(
        "{}",
        Request::new()
            .header("accept", "text/plain")
            .url("/status")
            .header("x-id", "7")
            .send()
    );
    println!(
        "{:?} {:?}",
        ConfigBuilder::default()
            .host("localhost")
            .port(8080)
            .retries(3)
            .build(),
        ConfigBuilder::default().port(80).build()
    );
    let mut versions = vec![
        Version {
            major: 2,
            minor: 0,
            patch: 0,
        },
        Version {
            major: 1,
            minor: 9,
            patch: 4,
        },
        Version {
            major: 1,
            minor: 10,
            patch: 0,
        },
    ];
    versions.sort();
    let names: BTreeMap<Version, &str> = versions
        .iter()
        .copied()
        .zip(["old", "current", "next"])
        .collect();
    let mut stability = vec![
        Stability::Deprecated,
        Stability::Experimental,
        Stability::Stable,
    ];
    stability.sort();
    println!("{versions:?} {names:?} {stability:?}");
    let key = UserKey {
        tenant: "acme".to_owned(),
        id: 7,
    };
    let users = HashMap::from([(key.clone(), "Ada")]);
    let keys = HashSet::from([
        key.clone(),
        UserKey {
            tenant: "acme".to_owned(),
            id: 8,
        },
    ]);
    println!(
        "{:?} {} {}",
        users.get(&key),
        keys.contains(&key),
        keys.len()
    );
    let settings = Settings {
        theme: "dark".to_owned(),
        ..Settings::default()
    };
    let point = Point { x: 1, y: 2 };
    let mut copied = point;
    copied.x = 9;
    let label = Label("first".to_owned());
    let mut cloned = label.clone();
    cloned.0.push_str(" copy");
    println!(
        "{settings:?} {point:?} {copied:?} {} {label:?} {cloned:?}",
        point.y + copied.y
    );
}

pub fn panic_case_invalid_builder() {
    let config = ConfigBuilder::default()
        .host("localhost")
        .build()
        .expect("valid configuration");
    println!("{config:?}");
}
