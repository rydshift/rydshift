//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's
//! that name the trait's associated type: an object generic code makes handed to the impl, one
//! the impl makes given back and called there, a mutable one the impl calls, and objects inside a
//! vector and an option.

use std::fmt::Debug;

trait Shower<P> {
    fn show(&self, part: &P) -> String;

    fn shown_twice(&self, part: &P) -> String {
        format!("{} {}", self.show(part), self.show(part))
    }
}

trait Counter<P> {
    fn count(&mut self, part: P) -> usize;
}

struct Plain;

impl<P: Debug> Shower<P> for Plain {
    fn show(&self, part: &P) -> String {
        format!("plain {part:?}")
    }
}

struct Fancy(u8);

impl<P: Debug> Shower<P> for Fancy {
    fn show(&self, part: &P) -> String {
        format!("fancy{} {part:?}", self.0)
    }
}

struct Tally(usize);

impl<P: Debug> Counter<P> for Tally {
    fn count(&mut self, part: P) -> usize {
        println!("counting {part:?}");
        self.0 = self.0.wrapping_add(1);
        self.0
    }
}

trait Framed: Debug {
    type Part: Debug + Clone;

    fn part(&self) -> Self::Part;

    fn framed(&self, shower: &dyn Shower<Self::Part>) -> String;

    fn shower(&self) -> Box<dyn Shower<Self::Part>>;

    fn counted(&self, counter: &mut dyn Counter<Self::Part>) -> usize;

    fn all(&self, showers: Vec<Box<dyn Shower<Self::Part>>>) -> Vec<String>;

    fn maybe(&self, shower: Option<&dyn Shower<Self::Part>>) -> String;
}

trait Framer {
    type Frame<V>: Framed
    where
        V: Debug + Clone;

    fn frame<V: Debug + Clone>(&self, value: V) -> Self::Frame<V>;
}

#[derive(Debug)]
struct Frame<V>(V, u8);

impl<V: Debug + Clone> Framed for Frame<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn framed(&self, shower: &dyn Shower<(V, u8)>) -> String {
        format!("<{}>", shower.shown_twice(&self.part()))
    }

    fn shower(&self) -> Box<dyn Shower<(V, u8)>> {
        Box::new(Fancy(self.1))
    }

    fn counted(&self, counter: &mut dyn Counter<(V, u8)>) -> usize {
        counter.count(self.part());
        counter.count(self.part())
    }

    fn all(&self, showers: Vec<Box<dyn Shower<(V, u8)>>>) -> Vec<String> {
        showers
            .iter()
            .map(|shower| shower.show(&self.part()))
            .collect()
    }

    fn maybe(&self, shower: Option<&dyn Shower<(V, u8)>>) -> String {
        shower.map_or_else(|| "none".to_owned(), |shower| shower.show(&self.part()))
    }
}

struct Framing(u8);

impl Framer for Framing {
    type Frame<V>
        = Frame<V>
    where
        V: Debug + Clone;

    fn frame<V: Debug + Clone>(&self, value: V) -> Frame<V> {
        Frame(value, self.0)
    }
}

fn frames<F: Framer>(framer: &F) -> String {
    let frame = framer.frame("tile");
    let framed = frame.framed(&Plain);
    let shower = frame.shower();
    let shown = shower.show(&frame.part());
    let twice = shower.shown_twice(&frame.part());
    let mut tally = Tally(10);
    let counted = frame.counted(&mut tally);
    let all = frame.all(vec![Box::new(Plain), Box::new(Fancy(7)), frame.shower()]);
    let some = frame.maybe(Some(&Fancy(1)));
    let none = frame.maybe(None);
    format!(
        "{framed} | {shown} | {twice} | {counted} {} | {all:?} | {some} | {none}",
        tally.0
    )
}

pub(super) fn object_requirements() {
    println!("{}", frames(&Framing(2)));
    println!("{}", frames(&Framing(5)));
}
