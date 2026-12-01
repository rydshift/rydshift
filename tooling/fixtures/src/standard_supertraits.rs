//! Standard traits as supertraits: each has a record of its own in the record of the trait that
//! names it, also where the trait names one at several arguments, through an associated type's
//! bound, a default method and a blanket impl.

mod conversions {
    trait Made: From<u8> + From<bool> {
        fn twice(value: u8) -> Self;
    }

    #[derive(Debug, Clone)]
    struct Count(u32);

    impl From<u8> for Count {
        fn from(value: u8) -> Self {
            Count(u32::from(value))
        }
    }

    impl From<bool> for Count {
        fn from(value: bool) -> Self {
            Count(if value { 100 } else { 200 })
        }
    }

    impl Made for Count {
        fn twice(value: u8) -> Self {
            Count(u32::from(value) * 2)
        }
    }

    fn make<Value: Made>(value: u8) -> (Value, Value, Value) {
        (Value::from(value), Value::from(true), Value::twice(value))
    }

    trait Given: Into<u8> + Into<bool> + Clone {}

    #[derive(Clone)]
    struct Small(u8);

    impl From<Small> for u8 {
        fn from(value: Small) -> u8 {
            value.0
        }
    }

    impl From<Small> for bool {
        fn from(value: Small) -> bool {
            value.0 > 3
        }
    }

    impl Given for Small {}

    fn give<Value: Given>(value: Value) -> (u8, bool) {
        (value.clone().into(), value.into())
    }

    trait Tried:
        TryFrom<u8, Error = String> + TryFrom<bool, Error = u8> + TryInto<i8, Error = bool>
    {
    }

    struct Checked(u8);

    impl TryFrom<u8> for Checked {
        type Error = String;

        fn try_from(value: u8) -> Result<Checked, String> {
            if value > 5 {
                Err(format!("big {value}"))
            } else {
                Ok(Checked(value))
            }
        }
    }

    impl TryFrom<bool> for Checked {
        type Error = u8;

        fn try_from(value: bool) -> Result<Checked, u8> {
            if value { Ok(Checked(1)) } else { Err(9) }
        }
    }

    impl TryFrom<Checked> for i8 {
        type Error = bool;

        fn try_from(value: Checked) -> Result<i8, bool> {
            if value.0 == 1 { Err(true) } else { Ok(-1) }
        }
    }

    impl Tried for Checked {}

    fn attempt<Value: Tried>(number: u8, flag: bool) {
        match <Value as TryFrom<u8>>::try_from(number) {
            Ok(made) => println!("{:?}", made.try_into()),
            Err(error) => println!("{error}"),
        }
        match <Value as TryFrom<bool>>::try_from(flag) {
            Ok(made) => println!("{:?}", TryInto::<i8>::try_into(made)),
            Err(error) => println!("{error}"),
        }
    }

    pub fn run() {
        let (first, flagged, doubled) = make::<Count>(4);
        println!("{first:?} {flagged:?} {}", doubled.0);
        println!("{:?}", give(Small(4)));
        attempt::<Checked>(3, true);
        attempt::<Checked>(8, false);
    }
}

mod parsed {
    use std::str::FromStr;

    trait Built: FromStr<Err = String> + Default + From<u8> {
        fn value(&self) -> u32;

        fn three() -> Self {
            Self::from(3)
        }
    }

    #[derive(Default)]
    struct Count(u32);

    impl From<u8> for Count {
        fn from(value: u8) -> Count {
            Count(u32::from(value))
        }
    }

    impl FromStr for Count {
        type Err = String;

        fn from_str(text: &str) -> Result<Count, String> {
            u8::try_from(text.len())
                .map(Count::from)
                .map_err(|error| error.to_string())
        }
    }

    impl Built for Count {
        fn value(&self) -> u32 {
            self.0
        }
    }

    trait Wrapped: From<u8> {
        fn wrapped(&self) -> u32;
    }

    impl<Value: Built> Wrapped for Value {
        fn wrapped(&self) -> u32 {
            self.value() + Value::three().value()
        }
    }

    fn wrap<Value: Wrapped>() -> u32 {
        Value::from(9).wrapped()
    }

    fn parse<Value: Built>(text: &str) -> Result<u32, String> {
        let made: Value = text.parse()?;
        Ok(made.value() + Value::default().value())
    }

    trait FromGiven<Given>: From<Given> {}

    impl<Given, Value: From<Given>> FromGiven<Given> for Value {}

    fn made<Given, Value: FromGiven<Given>>(given: Given) -> Value {
        given.into()
    }

    pub fn run() {
        println!("{} {}", wrap::<Count>(), made::<u8, u32>(7));
        println!("{:?} {}", parse::<Count>("four"), made::<_, String>("text"));
    }
}

mod owned {
    trait Snake: ToOwned {
        fn snake(&self) -> Self::Owned;
    }

    impl Snake for str {
        fn snake(&self) -> String {
            self.to_lowercase()
        }
    }

    trait Snek: ToOwned {
        fn snek(&self) -> Self::Owned;
    }

    impl<Value: ?Sized + Snake> Snek for Value {
        fn snek(&self) -> Self::Owned {
            self.snake()
        }
    }

    fn both<Value: Snake + ?Sized>(value: &Value) -> (Value::Owned, Value::Owned) {
        (value.to_owned(), value.snake())
    }

    trait Source {
        type Text: ToOwned + ?Sized;

        fn text(&self) -> &Self::Text;
    }

    struct Fixed;

    impl Source for Fixed {
        type Text = str;

        fn text(&self) -> &str {
            "fixed"
        }
    }

    fn kept<Value: Source>(value: &Value) -> <Value::Text as ToOwned>::Owned {
        let kept = value.text().to_owned();
        drop(value.text().to_owned());
        kept
    }

    pub fn run() {
        let (whole, lowered) = both("AbC");
        println!("{whole} {lowered} {} {}", "XyZ".snek(), kept(&Fixed));
    }
}

mod collected {
    use std::iter::{Product, Sum};

    trait Bag: Extend<u8> + Extend<bool> + Default {
        fn total(&self) -> u32;
    }

    #[derive(Default)]
    struct Count(u32);

    impl Extend<u8> for Count {
        fn extend<Items: IntoIterator<Item = u8>>(&mut self, items: Items) {
            for item in items {
                self.0 += u32::from(item);
            }
        }
    }

    impl Extend<bool> for Count {
        fn extend<Items: IntoIterator<Item = bool>>(&mut self, items: Items) {
            for item in items {
                self.0 += if item { 100 } else { 1000 };
            }
        }
    }

    impl Bag for Count {
        fn total(&self) -> u32 {
            self.0
        }
    }

    trait One: Extend<u8> {}

    impl One for Vec<u8> {}

    fn bag<Value: Bag>() -> u32 {
        let mut made = Value::default();
        made.extend(vec![1u8, 2]);
        made.extend([true, false]);
        made.total()
    }

    fn one<Value: One>(value: &mut Value) {
        value.extend([4, 5]);
    }

    trait Folded: Sum<u8> + Sum<bool> + Product<u8> + FromIterator<u8> + FromIterator<bool> {
        fn show(&self) -> u32;
    }

    impl Sum<u8> for Count {
        fn sum<Items: Iterator<Item = u8>>(items: Items) -> Count {
            Count(items.map(u32::from).sum())
        }
    }

    impl Sum<bool> for Count {
        fn sum<Items: Iterator<Item = bool>>(items: Items) -> Count {
            Count(items.map(|item| if item { 10 } else { 1 }).sum())
        }
    }

    impl Product<u8> for Count {
        fn product<Items: Iterator<Item = u8>>(items: Items) -> Count {
            Count(items.map(u32::from).product())
        }
    }

    impl FromIterator<u8> for Count {
        fn from_iter<Items: IntoIterator<Item = u8>>(items: Items) -> Count {
            Count(items.into_iter().map(u32::from).max().unwrap_or(0))
        }
    }

    impl FromIterator<bool> for Count {
        fn from_iter<Items: IntoIterator<Item = bool>>(items: Items) -> Count {
            Count(items.into_iter().map(|_| 1).sum())
        }
    }

    impl Folded for Count {
        fn show(&self) -> u32 {
            self.0
        }
    }

    fn folded<Value: Folded>() {
        let summed: Value = [1u8, 2, 3].into_iter().sum();
        let flagged: Value = [true, false].into_iter().sum();
        let multiplied: Value = [2u8, 5].into_iter().product();
        let largest: Value = [7u8, 3].into_iter().collect();
        let counted: Value = [true, true, false].into_iter().collect();
        println!(
            "{} {} {} {} {}",
            summed.show(),
            flagged.show(),
            multiplied.show(),
            largest.show(),
            counted.show()
        );
    }

    pub fn run() {
        let mut bytes = vec![1];
        one(&mut bytes);
        println!("{} {bytes:?}", bag::<Count>());
        folded::<Count>();
    }
}

mod bounded {
    trait Source {
        type Made: From<u8> + From<bool> + Into<u32> + Extend<u8>;
    }

    struct Count(u32);

    impl From<u8> for Count {
        fn from(value: u8) -> Count {
            Count(u32::from(value))
        }
    }

    impl From<bool> for Count {
        fn from(value: bool) -> Count {
            Count(u32::from(value) + 50)
        }
    }

    impl From<Count> for u32 {
        fn from(value: Count) -> u32 {
            value.0
        }
    }

    impl Extend<u8> for Count {
        fn extend<Items: IntoIterator<Item = u8>>(&mut self, items: Items) {
            for item in items {
                self.0 += u32::from(item);
            }
        }
    }

    struct Counts;

    impl Source for Counts {
        type Made = Count;
    }

    trait Middle: From<u8> + Into<u32> {}

    impl Middle for Count {}

    trait Top: Middle {}

    impl Top for Count {}

    trait Holds {
        type Held: Top;
    }

    impl Holds for Counts {
        type Held = Count;
    }

    fn made<Value: Source>() -> (u32, u32) {
        let mut first = Value::Made::from(4u8);
        first.extend([1, 2]);
        (first.into(), Value::Made::from(true).into())
    }

    fn deep<Value: Holds>() -> u32 {
        Value::Held::from(8).into()
    }

    pub fn run() {
        println!("{:?} {}", made::<Counts>(), deep::<Counts>());
    }
}

mod defaulted {
    trait Marked: Clone {
        fn mark(&self) -> u32;
    }

    trait Pairs<Other: Clone>: Clone {
        fn pairs(&self, other: &Other) -> (Self, Other)
        where
            Self: Sized,
        {
            (self.clone(), other.clone())
        }
    }

    #[derive(Debug)]
    struct Loud(u32);

    impl Clone for Loud {
        fn clone(&self) -> Loud {
            println!("loud");
            Loud(self.0 + 1)
        }
    }

    #[derive(Debug)]
    struct Soft(u32);

    impl Clone for Soft {
        fn clone(&self) -> Soft {
            println!("soft");
            Soft(self.0 + 10)
        }
    }

    impl Marked for Loud {
        fn mark(&self) -> u32 {
            self.0
        }
    }

    impl Pairs<Soft> for Loud {}

    pub fn run() {
        let (loud, soft) = Loud(1).pairs(&Soft(2));
        println!("{loud:?} {soft:?} {} {}", soft.0, Loud(3).mark());
    }
}

pub fn main() {
    conversions::run();
    parsed::run();
    owned::run();
    collected::run();
    bounded::run();
    defaulted::run();
}
