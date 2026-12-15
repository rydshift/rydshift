//! Covers: fixtures::parameter_bound_objects.
//! Trait objects of a trait whose methods name what a bound of its type parameter gives:
//! `dyn Feed<Origin>` takes an `Origin::Item`. Made, held and called by generic code, and by code
//! that knows the parameter, where the item is a flag, an option, a number, a tuple, a borrow and
//! a value with a destructor.

trait Source {
    type Item;

    fn item(&mut self) -> Self::Item;
}

trait Feed<Origin: Source> {
    fn feed(&mut self, item: Origin::Item) -> Option<Origin::Item>;

    fn last(&self) -> Option<&Origin::Item>;

    fn fed(&mut self, origin: &mut Origin) -> usize {
        let item = origin.item();
        usize::from(self.feed(item).is_some())
    }
}

/// Keeps the latest item, and gives back the one before.
struct Latest<Item> {
    item: Option<Item>,
}

impl<Origin: Source> Feed<Origin> for Latest<Origin::Item> {
    fn feed(&mut self, item: Origin::Item) -> Option<Origin::Item> {
        self.item.replace(item)
    }

    fn last(&self) -> Option<&Origin::Item> {
        self.item.as_ref()
    }
}

macro_rules! source {
    ($name:ident, $item:ty, $step:expr) => {
        struct $name(u32);

        impl Source for $name {
            type Item = $item;

            fn item(&mut self) -> $item {
                self.0 += 1;
                let step: fn(u32) -> $item = $step;
                step(self.0)
            }
        }
    };
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

source!(Flags, bool, |step| step % 2 == 0);
source!(Maybes, Option<u8>, |step| (step % 2 == 0)
    .then(|| u8::try_from(step).unwrap_or(0)));
source!(Pairs, (u32, String), |step| (step, step.to_string()));
source!(Wide, u64, |step| u64::from(step) << 40);
source!(Words, &'static str, |step| if step % 2 == 0 {
    "even"
} else {
    "odd"
});
source!(Drops, Noisy, Noisy);

fn boxed<'feed, Origin: Source<Item: 'feed>>() -> Box<dyn Feed<Origin> + 'feed> {
    Box::new(Latest { item: None })
}

fn all<Origin: Source>(feeds: &mut [Box<dyn Feed<Origin> + '_>], origin: &mut Origin) -> usize {
    feeds.iter_mut().map(|feed| feed.fed(origin)).sum()
}

fn lent<Origin: Source>(feed: &mut dyn Feed<Origin>, origin: &mut Origin) -> [bool; 2] {
    let item = origin.item();
    let before = feed.feed(item);
    [before.is_some(), feed.last().is_some()]
}

struct Line<'feed, Origin: Source> {
    feed: Box<dyn Feed<Origin> + 'feed>,
    origin: Origin,
}

impl<'feed, Origin: Source<Item: 'feed>> Line<'feed, Origin> {
    fn new(origin: Origin) -> Self {
        Line {
            feed: boxed(),
            origin,
        }
    }

    fn run(&mut self, steps: usize) -> Option<&Origin::Item> {
        for _ in 0..steps {
            let item = self.origin.item();
            drop(self.feed.feed(item));
        }
        self.feed.last()
    }
}

pub fn main() {
    println!("{:?}", Line::new(Flags(0)).run(2));
    println!("{:?}", Line::new(Maybes(0)).run(3));
    println!("{:?}", Line::new(Pairs(0)).run(3));
    println!("{:?}", Line::new(Wide(0)).run(1));
    println!("{:?}", Line::new(Words(0)).run(1));
    println!("{:?}", Line::new(Drops(0)).run(2).map(|noisy| noisy.0));
    let mut feed: Box<dyn Feed<Flags>> = boxed();
    println!("{:?} {:?}", feed.feed(true), feed.feed(false));
    println!("{:?}", lent(&mut *feed, &mut Flags(7)));
    println!("{:?}", feed.last());
    let mut feeds: Vec<Box<dyn Feed<Drops>>> = vec![boxed(), boxed()];
    let mut origin = Drops(10);
    println!("{}", all(&mut feeds, &mut origin));
    println!("{}", all(&mut feeds, &mut origin));
    let maybes: &mut dyn Feed<Maybes> = &mut Latest { item: Some(None) };
    println!("{:?} {:?}", maybes.feed(Some(4)), maybes.last());
    println!("end");
}
