//! Generic island functions whose proxies' generic methods hand the program the island's own
//! values. A method of the program's may take them by type parameters whose bounds name one
//! another, as a serializer's `collect_map` takes pairs of keys and values, each crossing as an
//! island value of its own, and a method of a bound may take several of them side by side as a
//! slice, shared or to change, or one it was lent as a slice of one, which a cell in it changes
//! in place. One may name a lifetime of its own that what it hands an island value borrows for,
//! or a type of a module private to its own, which the island value names by its re-export. A
//! method that answers a reference to a value of a slot, as `Iterator::by_ref` does, answers the
//! value it is called on, or another the program lends for the call. A source that lends for a
//! lifetime of its own may name a fault of its own type, which the program hands back without
//! calling a method of it, as a deserializer's error is.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// What the island hands its own values to, by a parameter of pairs of two others.
pub trait Collector {
    fn collect<Key: Tagged, Value: Tagged, Pairs: IntoIterator<Item = (Key, Value)>>(
        &mut self,
        pairs: Pairs,
    ) -> String;

    fn noted<Value: Tagged>(&self, value: &Value) -> String;
}

/// What the program reads of a value of the island's, and of several side by side, as
/// `Hash::hash_slice` takes them.
pub trait Tagged {
    fn label(&self) -> String;

    fn labels(values: &[Self]) -> String
    where
        Self: Sized,
    {
        values
            .iter()
            .map(Self::label)
            .collect::<Vec<String>>()
            .join("+")
    }

    fn raise(_values: &mut [Self])
    where
        Self: Sized,
    {
    }
}

impl Tagged for u32 {
    fn label(&self) -> String {
        format!("#{self}")
    }
}

/// A word of the island's, which says when the island drops it.
pub struct Word(&'static str);

impl Tagged for Word {
    fn label(&self) -> String {
        self.0.to_owned()
    }

    fn labels(values: &[Self]) -> String {
        values
            .iter()
            .map(|word| word.0)
            .collect::<Vec<&str>>()
            .join("&")
    }

    fn raise(values: &mut [Self]) {
        for word in values {
            word.0 = match word.0 {
                "one" => "ONE",
                "two" => "TWO",
                other => other,
            };
        }
    }
}

impl Drop for Word {
    fn drop(&mut self) {
        println!("the island drops {}", self.0);
    }
}

/// A count of the island's, which its labels change through a shared slice.
pub struct Count(std::cell::Cell<u32>);

impl Tagged for Count {
    fn label(&self) -> String {
        format!("count {}", self.0.get())
    }

    fn labels(values: &[Self]) -> String {
        values
            .iter()
            .map(|count| {
                count.0.set(count.0.get().saturating_add(1));
                count.0.get().to_string()
            })
            .collect::<Vec<String>>()
            .join("+")
    }
}

/// Writes the pairs it collects one by one, counting them.
struct Listing {
    collected: usize,
}

impl Collector for Listing {
    fn collect<Key: Tagged, Value: Tagged, Pairs: IntoIterator<Item = (Key, Value)>>(
        &mut self,
        pairs: Pairs,
    ) -> String {
        let mut keys = Vec::new();
        let mut values = Vec::new();
        for (key, value) in pairs {
            self.collected = self.collected.saturating_add(1);
            keys.push(key);
            values.push(value);
        }
        let before = format!("{} {}", Key::labels(&keys), Value::labels(&values));
        Value::raise(&mut values);
        let written: Vec<String> = keys
            .iter()
            .zip(&values)
            .map(|(key, value)| format!("{}={}", key.label(), value.label()))
            .collect();
        format!(
            "{} [{before}, then {}]",
            written.join(", "),
            Value::labels(&values)
        )
    }

    /// Labels the one value it is lent as a slice of it, twice.
    fn noted<Value: Tagged>(&self, value: &Value) -> String {
        let once = Value::labels(std::slice::from_ref(value));
        let twice = Value::labels(std::slice::from_ref(value));
        format!("{once} {twice} {}", value.label())
    }
}

/// Hands the program's collector pairs of the island's own values.
fn collected<Collecting: Collector>(collector: &mut Collecting) -> String {
    set_aside!();
    let noted = collector.noted(&Count(std::cell::Cell::new(0)));
    format!(
        "{} noted {noted}",
        collector.collect(vec![(1_u32, Word("one")), (2, Word("two"))])
    )
}

/// What gathers names it lends into a collection of the island's choosing.
pub trait Gatherer {
    fn gather<'names, Gathered: Default + Extend<&'names str>>(&'names self) -> Gathered;
}

/// Names the program owns, which it lends to what the island gathers them into.
struct Roster(Vec<String>);

impl Gatherer for Roster {
    fn gather<'names, Gathered: Default + Extend<&'names str>>(&'names self) -> Gathered {
        let mut gathered = Gathered::default();
        gathered.extend(self.0.iter().map(String::as_str));
        gathered.extend(["last"]);
        gathered
    }
}

/// Has the program gather its names into a vector of the island's, whose island value borrows
/// for as long as the names.
fn gathered<Gathering: Gatherer>(gatherer: &Gathering) -> String {
    set_aside!();
    let names: Vec<&str> = gatherer.gather();
    format!("{names:?}")
}

mod hidden {
    /// A setting of a module private to its own, which the crate names by its re-export.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Setting {
        pub level: u8,
    }
}

pub use hidden::Setting;

/// What gathers settings into a collection of the island's choosing.
pub trait Settings {
    fn settings<Gathered: Default + Extend<Setting>>(&self) -> Gathered;
}

impl Settings for Roster {
    fn settings<Gathered: Default + Extend<Setting>>(&self) -> Gathered {
        let mut gathered = Gathered::default();
        gathered.extend(self.0.iter().map(|name| Setting {
            level: u8::try_from(name.len()).unwrap_or(u8::MAX),
        }));
        gathered
    }
}

/// Has the program gather settings into a vector of the island's, whose island value names
/// the setting by the path its re-export gives it.
fn settled<Settled: Settings>(settings: &Settled) -> String {
    set_aside!();
    let found: Vec<Setting> = settings.settings();
    format!("{found:?}")
}

/// The program's iterator, which lends its inner one by reference where it has one.
struct Relay {
    name: &'static str,
    left: u32,
    inner: Option<Box<Relay>>,
}

impl Iterator for Relay {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }

    fn by_ref(&mut self) -> &mut Self {
        println!("{} lends by reference", self.name);
        match &mut self.inner {
            Some(inner) => inner,
            None => self,
        }
    }
}

/// Takes two from the program's iterator by reference, then the rest from the iterator itself.
fn split_walk<Walking: Iterator<Item = u32>>(mut walking: Walking) -> (Vec<u32>, Vec<u32>) {
    set_aside!();
    let first = walking.by_ref().take(2).collect();
    (first, walking.collect())
}

/// What lends words that live as long as `'text`, and names the fault it stops with.
pub trait Source<'text> {
    type Fault: Faulty;

    fn word(&mut self) -> Option<&'text str>;

    fn stopped(&self) -> Self::Fault;
}

/// What the island says of a fault of its source.
pub trait Faulty {
    fn describe(&self) -> String;
}

/// What the program reads from a source of the island's, as `Deserialize` reads a deserializer.
pub trait Parsed<'text>: Sized {
    fn parsed<Reading: Source<'text>>(source: Reading) -> Result<Self, Reading::Fault>;
}

/// The island's words of a text.
struct Words<'text>(std::str::SplitWhitespace<'text>);

/// Where the island's words ran out.
struct Exhausted;

impl Faulty for Exhausted {
    fn describe(&self) -> String {
        "the words ran out".to_owned()
    }
}

impl<'text> Source<'text> for Words<'text> {
    type Fault = Exhausted;

    fn word(&mut self) -> Option<&'text str> {
        self.0.next()
    }

    fn stopped(&self) -> Exhausted {
        Exhausted
    }
}

/// Two words of the program's, borrowed from the text.
struct Pair<'text>(&'text str, &'text str);

impl std::fmt::Display for Pair<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} then {}", self.0, self.1)
    }
}

impl<'text> Parsed<'text> for Pair<'text> {
    fn parsed<Reading: Source<'text>>(mut source: Reading) -> Result<Self, Reading::Fault> {
        match (source.word(), source.word()) {
            (Some(first), Some(second)) => Ok(Pair(first, second)),
            (None, _) | (_, None) => Err(source.stopped()),
        }
    }
}

/// Has the program read what it parses from the island's words of `text`.
fn parse<'text, Parsing: Parsed<'text> + std::fmt::Display>(text: &'text str) -> String {
    set_aside!();
    match Parsing::parsed(Words(text.split_whitespace())) {
        Ok(parsed) => parsed.to_string(),
        Err(fault) => fault.describe(),
    }
}

pub fn main() {
    let mut listing = Listing { collected: 0 };
    println!(
        "collected {} in {} pairs",
        collected(&mut listing),
        listing.collected
    );
    println!(
        "gathered {}",
        gathered(&Roster(vec!["ada".to_owned(), "grace".to_owned()]))
    );
    println!("settled {}", settled(&Roster(vec!["ada".to_owned()])));
    let alone = Relay {
        name: "alone",
        left: 5,
        inner: None,
    };
    println!("split {:?}", split_walk(alone));
    let nested = Relay {
        name: "outer",
        left: 3,
        inner: Some(Box::new(Relay {
            name: "inner",
            left: 4,
            inner: None,
        })),
    };
    println!("split {:?}", split_walk(nested));
    println!("parsed {}", parse::<Pair<'_>>("left right"));
    println!("parsed {}", parse::<Pair<'_>>("alone"));
}
