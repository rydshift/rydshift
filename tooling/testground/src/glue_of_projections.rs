//! Covers: fixtures::projection_glue.
//! Values of a type a method's own bound on an associated type gives, dropped by generic code:
//! what `<Holding::Item as Source>::Item` is, where only the method says that `Holding::Item` is
//! a `Source`; in a trait's default method, an impl's, an inherent one and a function, moved,
//! replaced, discarded and left in a container; and what such a bound by a trait of the standard
//! library's gives, of what a bound of the trait's own parameter gives and of what `Self` gives.

use std::ops::Add;
use std::str::FromStr;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Source {
    type Item;

    fn item(&self) -> Self::Item;
}

struct Names(&'static str);

impl Source for Names {
    type Item = Noisy;

    fn item(&self) -> Noisy {
        Noisy(self.0)
    }
}

struct Shelf(&'static str);

impl Source for Shelf {
    type Item = Names;

    fn item(&self) -> Names {
        Names(self.0)
    }
}

struct Counts(u8);

impl Source for Counts {
    type Item = Vec<Option<Noisy>>;

    fn item(&self) -> Vec<Option<Noisy>> {
        (0..self.0).map(|_| Some(Noisy("counted"))).collect()
    }
}

struct Tallies(u8);

impl Source for Tallies {
    type Item = Counts;

    fn item(&self) -> Counts {
        Counts(self.0)
    }
}

trait Taking {
    fn taken<Holding: Source<Item: Source>>(&self, holding: &Holding) {
        let first = holding.item().item();
        println!("{} has one", self.name());
        let mut kept = Some(holding.item().item());
        println!("{} kept it {}", self.name(), kept.is_some());
        kept = None;
        println!("{} replaced it {}", self.name(), kept.is_none());
        drop(first);
    }

    fn given<Holding: Source>(&self, holding: &Holding) -> Option<<Holding::Item as Source>::Item>
    where
        Holding::Item: Source;

    fn name(&self) -> &'static str;
}

struct Eager;

impl Taking for Eager {
    fn given<Holding: Source>(&self, holding: &Holding) -> Option<<Holding::Item as Source>::Item>
    where
        Holding::Item: Source,
    {
        holding.item().item();
        let mut pair = (holding.item().item(), holding.item().item());
        pair.0 = holding.item().item();
        let (first, _) = pair;
        Some(first)
    }

    fn name(&self) -> &'static str {
        "eager"
    }
}

struct Lazy;

impl Taking for Lazy {
    fn given<Holding: Source>(&self, _holding: &Holding) -> Option<<Holding::Item as Source>::Item>
    where
        Holding::Item: Source,
    {
        None
    }

    fn name(&self) -> &'static str {
        "lazy"
    }
}

struct Keeper<Holding>(Holding);

impl<Holding: Source> Keeper<Holding> {
    fn gathered(&self, count: usize) -> Vec<<Holding::Item as Source>::Item>
    where
        Holding::Item: Source,
    {
        let mut items = Vec::new();
        for _ in 0..count {
            items.push(self.0.item().item());
        }
        items.truncate(1);
        items
    }
}

fn through<By: Taking, Holding>(by: &By, holding: &Holding) -> bool
where
    Holding: Source,
    Holding::Item: Source,
{
    by.taken(holding);
    let given = by.given(holding);
    println!("through {}", given.is_some());
    given.is_some()
}

struct Refused(String);

impl Drop for Refused {
    fn drop(&mut self) {
        println!("refused {}", self.0);
    }
}

struct Parsed(Noisy);

impl FromStr for Parsed {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Refused> {
        if text == "noisy" {
            Ok(Parsed(Noisy("parsed")))
        } else {
            Err(Refused(text.to_owned()))
        }
    }
}

impl Add for Parsed {
    type Output = Noisy;

    fn add(self, right: Parsed) -> Noisy {
        println!("added {} to {}", right.0.0, self.0.0);
        Noisy("sum")
    }
}

struct Texts(&'static str);

impl Source for Texts {
    type Item = Parsed;

    fn item(&self) -> Parsed {
        Parsed(Noisy(self.0))
    }
}

struct Lists;

impl Source for Lists {
    type Item = Vec<Noisy>;

    fn item(&self) -> Vec<Noisy> {
        vec![Noisy("first"), Noisy("second"), Noisy("third")]
    }
}

trait Reading<Holding: Source>: Source {
    fn parsed(&self, text: &str)
    where
        Holding::Item: FromStr,
    {
        let parsed = text.parse::<Holding::Item>();
        println!("parsed {}", parsed.is_ok());
    }

    #[expect(
        unused_assignments,
        reason = "the first sum is dropped unread, as the second is assigned over it"
    )]
    fn summed(&self, left: &Holding, right: &Holding)
    where
        Holding::Item: Add,
    {
        let mut sum = left.item() + right.item();
        println!("summed");
        sum = right.item() + left.item();
        println!("summed again");
        drop(sum);
    }

    fn first(&self, holding: &Holding) -> Option<<Holding::Item as IntoIterator>::Item>
    where
        Holding::Item: IntoIterator,
    {
        let mut items = holding.item().into_iter();
        items.next();
        items.next()
    }

    fn own(&self) -> usize
    where
        Self::Item: IntoIterator,
    {
        let mut items = self.item().into_iter();
        let first = items.next();
        println!("own first {}", first.is_some());
        items.count()
    }
}

impl<Holding: Source> Reading<Holding> for Lists {}

struct Rows;

impl Source for Rows {
    type Item = Vec<Noisy>;

    fn item(&self) -> Vec<Noisy> {
        vec![Noisy("row one"), Noisy("row two")]
    }
}

impl<Holding: Source> Reading<Holding> for Rows {
    fn first(&self, holding: &Holding) -> Option<<Holding::Item as IntoIterator>::Item>
    where
        Holding::Item: IntoIterator,
    {
        let mut items = holding.item().into_iter();
        let first = items.next();
        println!("rows first {}", first.is_some());
        first
    }

    fn own(&self) -> usize
    where
        Self::Item: IntoIterator,
    {
        let items = self.item();
        println!("rows own {}", items.len());
        items.len()
    }
}

fn first_of<Reader: Reading<Holding>, Holding: Source>(reader: &Reader, holding: &Holding) -> bool
where
    Holding::Item: IntoIterator,
{
    let first = reader.first(holding);
    println!("first of {}", first.is_some());
    first.is_some()
}

pub fn main() {
    println!("{}", through(&Eager, &Shelf("named")));
    println!("{}", through(&Lazy, &Shelf("idle")));
    println!("{}", through(&Eager, &Tallies(2)));
    let gathered = Keeper(Shelf("kept")).gathered(3);
    println!("gathered {}", gathered.len());
    drop(gathered);
    Eager.given(&Shelf("unused"));
    Reading::<Texts>::parsed(&Lists, "noisy");
    Reading::<Texts>::parsed(&Lists, "quiet");
    Lists.summed(&Texts("left"), &Texts("right"));
    println!("{}", Lists.first(&Lists).is_some());
    println!("{}", Reading::<Texts>::own(&Lists));
    println!("{}", Rows.first(&Lists).is_some());
    println!("{}", Reading::<Texts>::own(&Rows));
    println!("{}", first_of(&Lists, &Rows));
    println!("{}", first_of(&Rows, &Lists));
    println!("end");
}
