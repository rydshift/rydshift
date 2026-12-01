//! Operators, comparisons, views and ranges as supertraits, each at several arguments, of generic
//! code and of trait objects.

mod operators {
    use std::fmt::Debug;
    use std::ops::{Add, AddAssign, Index, Mul};

    trait Number:
        Add<u8, Output = u32>
        + Add<bool, Output = i64>
        + Mul<Output = Self>
        + AddAssign<u8>
        + AddAssign<bool>
        + Copy
        + PartialEq<u8>
        + PartialEq<bool>
    {
    }

    #[derive(Clone, Copy, Debug)]
    struct Count(u32);

    impl Add<u8> for Count {
        type Output = u32;

        fn add(self, other: u8) -> u32 {
            self.0 + u32::from(other)
        }
    }

    impl Add<bool> for Count {
        type Output = i64;

        fn add(self, other: bool) -> i64 {
            if other { -1 } else { i64::from(self.0) }
        }
    }

    impl Mul for Count {
        type Output = Count;

        fn mul(self, other: Count) -> Count {
            Count(self.0 * other.0)
        }
    }

    impl AddAssign<u8> for Count {
        fn add_assign(&mut self, other: u8) {
            self.0 += u32::from(other);
        }
    }

    impl AddAssign<bool> for Count {
        fn add_assign(&mut self, other: bool) {
            if other {
                self.0 += 1000;
            }
        }
    }

    impl PartialEq<u8> for Count {
        fn eq(&self, other: &u8) -> bool {
            self.0 == u32::from(*other)
        }
    }

    impl PartialEq<bool> for Count {
        fn eq(&self, other: &bool) -> bool {
            *other
        }
    }

    impl Number for Count {}

    trait Looked: Index<u8, Output = u8> + Index<bool, Output = str> {}

    struct Pair(u8, u8);

    impl Index<u8> for Pair {
        type Output = u8;

        fn index(&self, place: u8) -> &u8 {
            if place == 0 { &self.0 } else { &self.1 }
        }
    }

    impl Index<bool> for Pair {
        type Output = str;

        fn index(&self, flag: bool) -> &str {
            if flag { "yes" } else { "no" }
        }
    }

    impl Looked for Pair {}

    fn looked<Value: Looked>(value: &Value) {
        println!("{} {}", value[1u8], &value[true]);
    }

    trait Holder {
        type Held: Looked;

        fn held(self) -> Self::Held;
    }

    impl Holder for u8 {
        type Held = Pair;

        fn held(self) -> Pair {
            Pair(self, self + 1)
        }
    }

    fn holder<Value: Holder>(value: Value) {
        let held = value.held();
        looked(&held);
        println!("{} {}", held[0u8], &held[false]);
    }

    fn number<Value: Number + Debug>(mut value: Value) {
        println!("{} {}", value + 1u8, value + true);
        value += 3u8;
        value += true;
        let same = value == 5u8;
        println!("{:?} {same} {}", value * value, value.eq(&true));
    }

    pub fn run() {
        number(Count(2));
        looked(&Pair(1, 2));
        holder(6u8);
    }
}

mod ranges {
    use std::ops::{Bound, Range, RangeBounds, RangeFull};

    trait Span: RangeBounds<u32> {
        fn has(&self, value: u32) -> bool {
            self.contains(&value)
        }
    }

    impl Span for Range<u32> {}

    impl Span for RangeFull {}

    struct Own;

    impl RangeBounds<u32> for Own {
        fn start_bound(&self) -> Bound<&u32> {
            Bound::Included(&3)
        }

        fn end_bound(&self) -> Bound<&u32> {
            Bound::Unbounded
        }
    }

    impl Span for Own {}

    fn span<Value: Span>(value: &Value) {
        println!(
            "{} {} {:?} {:?}",
            value.has(2),
            value.contains(&9),
            value.start_bound(),
            value.end_bound()
        );
    }

    pub fn run() {
        span(&(1..5));
        span(&..);
        span(&Own);
    }
}

mod views {
    trait Named: AsRef<[u8]> {}

    trait Text: Named + AsRef<str> {
        fn length(&self) -> usize {
            let text: &str = self.as_ref();
            text.len()
        }
    }

    struct Words(String, Vec<u8>);

    impl AsRef<str> for Words {
        fn as_ref(&self) -> &str {
            &self.0
        }
    }

    impl AsRef<[u8]> for Words {
        fn as_ref(&self) -> &[u8] {
            &self.1
        }
    }

    impl Named for Words {}

    impl Text for Words {}

    fn bytes<Value: AsRef<[u8]> + ?Sized>(value: &Value) -> usize {
        value.as_ref().len()
    }

    fn text<Value: AsRef<str> + ?Sized>(value: &Value) -> usize {
        value.as_ref().len()
    }

    fn all<Value: Text + ?Sized>(value: &Value) -> (usize, usize, usize) {
        (bytes(value), text(value), value.length())
    }

    fn named<Value: Named + ?Sized>(value: &Value) -> usize {
        bytes(value)
    }

    fn words(text: &str) -> Words {
        Words(text.to_owned(), vec![7; 2])
    }

    pub fn run() {
        let made = words("héllo");
        println!("{:?} {}", all(&made), named(&made));
        let object: &dyn Text = &made;
        println!(
            "{:?} {} {} {}",
            all(object),
            named(object),
            bytes(object),
            text(object)
        );
        let upcast: &dyn Named = object;
        println!("{} {}", named(upcast), bytes(upcast));
        let boxed: Box<dyn Text> = Box::new(words("xy"));
        let boxed: Box<dyn Named> = boxed;
        println!("{}", bytes(&*boxed));
    }
}

pub fn main() {
    operators::run();
    ranges::run();
    views::run();
}
