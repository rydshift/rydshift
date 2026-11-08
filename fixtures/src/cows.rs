//! `Cow` of anything but `str`: borrowed or owned, which a program tells apart. `to_mut` clones
//! what it borrows once, `into_owned` clones it then, an owned one drops what it owns and a
//! borrowed one nothing, and generic code over what it borrows owns by `ToOwned`.

use std::borrow::{Borrow, Cow};
use std::fmt::{self, Debug, Display};

#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

/// A borrowed value whose owned form is a distinct type supplied by this crate.
#[derive(Debug, PartialEq)]
struct Label(String);

#[derive(Debug, PartialEq)]
struct OwnedLabel(Label);

impl ToOwned for Label {
    type Owned = OwnedLabel;

    fn to_owned(&self) -> Self::Owned {
        println!("own {}", self.0);
        OwnedLabel(Label(self.0.clone()))
    }
}

impl Borrow<Label> for OwnedLabel {
    fn borrow(&self) -> &Label {
        println!("borrow {}", self.0.0);
        &self.0
    }
}

impl Display for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

/// A value that says when it is cloned and when it is dropped.
#[derive(Debug, PartialEq)]
struct Loud(&'static str);

impl Clone for Loud {
    fn clone(&self) -> Self {
        println!("clone {}", self.0);
        Loud(self.0)
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// What a `Cow` says of itself: whether it borrows or owns, and what it holds.
trait Described {
    fn kind(&self) -> &'static str;

    fn shown(&self) -> String;
}

impl<B: ?Sized + ToOwned + Debug> Described for Cow<'_, B>
where
    B::Owned: Debug,
{
    fn kind(&self) -> &'static str {
        match self {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        }
    }

    fn shown(&self) -> String {
        format!("{} {self:?}", self.kind())
    }
}

fn names(names: Cow<'_, [String]>) -> usize {
    names.len()
}

pub fn main() {
    let listed = vec![String::from("a"), String::from("b")];
    let borrowed: Cow<'_, [String]> = Cow::Borrowed(&listed);
    let owned: Cow<'_, [String]> = Cow::Owned(vec![String::from("c")]);
    println!("{} {}", names(borrowed.clone()), names(owned.clone()));
    println!("{} {}", borrowed.shown(), owned.shown());
    let same: Cow<'_, [String]> = Cow::Owned(listed.clone());
    println!("{}", borrowed == same);
    let mut changed = borrowed.clone();
    changed.to_mut().push(String::from("z"));
    println!("{} {changed:?} {listed:?}", changed.kind());
    let point = Point { x: 1, y: 2 };
    let cow: Cow<'_, Point> = Cow::Borrowed(&point);
    println!("{cow} {cow:?} {}", cow.x + cow.y);
    let mut moved = cow.clone();
    moved.to_mut().x = 10;
    println!("{moved} {point} {}", moved.kind());
    println!("{:?}", cow.into_owned());
    let from_slice: Cow<'_, [u8]> = Cow::from(&[1u8, 2][..]);
    let from_vec: Cow<'_, [u8]> = Cow::from(vec![3u8]);
    let kept = vec![4u8];
    let from_borrowed_vec: Cow<'_, [u8]> = Cow::from(&kept);
    println!(
        "{} {} {}",
        from_slice.kind(),
        from_vec.kind(),
        from_borrowed_vec.kind()
    );
    let empty: Cow<'_, [u8]> = Cow::default();
    println!("{} {empty:?}", empty.kind());
    let loud = [Loud("kept")];
    {
        let lent: Cow<'_, [Loud]> = Cow::Borrowed(&loud);
        let made = lent.into_owned();
        println!("made {}", made.len());
    }
    {
        let mut owning: Cow<'_, [Loud]> = Cow::Borrowed(&loud);
        owning.to_mut();
        owning.to_mut();
        println!("owning {}", owning.kind());
    }
    let words: Vec<Cow<'_, str>> = ["a", "bc"].into_iter().map(Cow::Borrowed).collect();
    let made: Vec<Cow<'_, str>> = vec![String::from("def")]
        .into_iter()
        .map(Cow::Owned)
        .collect();
    let text: Cow<'_, str> = Cow::Borrowed("ghij");
    let lengths: usize = words.iter().chain(&made).map(|word| word.len()).sum();
    println!("{words:?} {made:?} {text} {lengths}");
    let label = Label(String::from("lent"));
    let mut custom: Cow<'_, Label> = Cow::Borrowed(&label);
    custom.to_mut().0.0.push('!');
    println!("{} {custom:?}", custom.0);
    let owned_custom = Cow::Borrowed(&label).into_owned();
    println!("{owned_custom:?}");
    let custom: Cow<'_, Label> = Cow::Owned(OwnedLabel(Label(String::from("held"))));
    println!("{}", custom.0);
    println!("end");
}
