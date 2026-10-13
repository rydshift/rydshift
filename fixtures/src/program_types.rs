use std::collections::{BTreeMap, HashMap, HashSet};
use std::convert::TryFrom;
use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::ops::{Add, Deref, Mul};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Meters(i32);

impl Deref for Meters {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Add for Meters {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self(self.0 + other.0)
    }
}

impl Mul<i32> for Meters {
    type Output = Self;

    fn mul(self, factor: i32) -> Self::Output {
        Self(self.0 * factor)
    }
}

impl Display for Meters {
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

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        i32::try_from(value)
            .map(Self)
            .map_err(|_| "distance out of range")
    }
}

impl FromStr for Meters {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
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

#[derive(Debug)]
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

#[derive(Debug, PartialEq)]
struct Config {
    host: String,
    port: u16,
    retries: u8,
}

#[derive(Debug, Default)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Version {
    major: u8,
    minor: u8,
    patch: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stability {
    Experimental,
    Stable,
    Deprecated,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UserKey {
    tenant: String,
    id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Settings {
    theme: String,
    page_size: usize,
    alerts: bool,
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

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct Label(String);

#[derive(Debug)]
struct Buffer<const N: usize> {
    values: [i32; N],
}

impl<const N: usize> Buffer<N> {
    fn sum(&self) -> i32 {
        self.values.iter().sum()
    }
}

trait CollectValues {
    type Item;
    type Output;
    fn collect_values(values: &[Self::Item]) -> Self::Output;
}

struct VectorCollector;

impl CollectValues for VectorCollector {
    type Item = i32;
    type Output = Vec<i32>;

    fn collect_values(values: &[Self::Item]) -> Self::Output {
        values.iter().map(|value| value * 2).collect()
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("display:{self}")
    }
}

pub fn main() {
    let distance = Meters::from(7) + Meters(5) * 3;
    println!("newtype {distance} deref {}", *distance);
    for text in ["42m", "-7m", "oops", "8"] {
        println!("parse {text} {:?}", text.parse::<Meters>());
    }
    println!(
        "try {:?} {:?}",
        Meters::try_from(120_i64),
        Meters::try_from(i64::MAX)
    );

    let request = Request::new()
        .header("accept", "text/plain")
        .url("/status")
        .header("x-id", "7");
    println!("request {}", request.send());
    println!(
        "builder {:?}",
        ConfigBuilder::default()
            .host("localhost")
            .port(8080)
            .retries(3)
            .build()
    );
    println!(
        "builder error {:?}",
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
    let version_names: BTreeMap<_, _> = versions
        .iter()
        .copied()
        .zip(["old", "current", "next"])
        .collect();
    println!("ordered {:?} {:?}", versions, version_names);
    let mut stability = vec![
        Stability::Deprecated,
        Stability::Experimental,
        Stability::Stable,
    ];
    stability.sort();
    println!("enum order {:?}", stability);

    let key = UserKey {
        tenant: "acme".to_owned(),
        id: 7,
    };
    let mut users = HashMap::new();
    users.insert(key.clone(), "Ada");
    let keys = HashSet::from([
        key.clone(),
        UserKey {
            tenant: "acme".to_owned(),
            id: 8,
        },
    ]);
    println!(
        "hash {:?} {} {}",
        users.get(&key),
        keys.contains(&key),
        keys.len()
    );

    let settings = Settings {
        theme: "dark".to_owned(),
        ..Settings::default()
    };
    println!("default {:?}", settings);
    let point = Point { x: 1, y: 2 };
    let mut copied = point;
    copied.x = 9;
    println!("copy {:?} {:?} ysum {}", point, copied, point.y + copied.y);
    let label = Label("first".to_owned());
    let mut cloned = label.clone();
    cloned.0.push_str(" copy");
    println!("clone {:?} {:?}", label, cloned);

    let small = Buffer { values: [1, 2, 3] };
    let large = Buffer {
        values: [2, 4, 6, 8, 10],
    };
    println!("buffers {} {}", small.sum(), large.sum());
    println!(
        "associated {:?}",
        VectorCollector::collect_values(&[1, 3, 5])
    );
    println!("blanket {}", Meters(33).describe());
}

pub fn panic_case_invalid_builder() {
    let config = ConfigBuilder::default()
        .host("localhost")
        .build()
        .expect("valid configuration");
    println!("{config:?}");
}
