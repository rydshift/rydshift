//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's
//! whose trait's methods have bounds of their own on its parameter, which names the trait's
//! associated type: one the associated type's bound meets, called by generic code and by the impl,
//! ones only the impl's type meets, by the standard library's traits and by one of the crate's,
//! called by the impl on objects generic code makes, and one no type meets, left uncalled, of
//! objects handed lent, boxed and inside a vector, and given back.

use std::fmt::Debug;
use std::ops::Add;

trait Labelled {
    fn label(&self) -> String;
}

impl<V: Debug> Labelled for (V, u8) {
    fn label(&self) -> String {
        format!("label {:?}/{}", self.0, self.1)
    }
}

trait Shower<P> {
    fn show(&self, part: &P) -> String;

    fn twice(&self, part: &P) -> (P, P)
    where
        P: Clone;

    fn fresh(&self) -> String
    where
        P: Default + Debug;

    fn summed(&self, part: P) -> P
    where
        P: Add<Output = P> + Copy;

    fn labelled(&self, part: &P) -> String
    where
        P: Labelled;
}

struct Plain;

impl<P: Debug> Shower<P> for Plain {
    fn show(&self, part: &P) -> String {
        format!("plain {part:?}")
    }

    fn twice(&self, part: &P) -> (P, P)
    where
        P: Clone,
    {
        println!("plain twice {part:?}");
        (part.clone(), part.clone())
    }

    fn fresh(&self) -> String
    where
        P: Default + Debug,
    {
        format!("plain fresh {:?}", P::default())
    }

    fn summed(&self, part: P) -> P
    where
        P: Add<Output = P> + Copy,
    {
        part + part
    }

    fn labelled(&self, part: &P) -> String
    where
        P: Labelled,
    {
        format!("plain {}", part.label())
    }
}

struct Fancy(u8);

impl<P: Debug> Shower<P> for Fancy {
    fn show(&self, part: &P) -> String {
        format!("fancy{} {part:?}", self.0)
    }

    fn twice(&self, part: &P) -> (P, P)
    where
        P: Clone,
    {
        println!("fancy{} twice {part:?}", self.0);
        (part.clone(), part.clone())
    }

    fn fresh(&self) -> String
    where
        P: Default + Debug,
    {
        format!("fancy{} fresh {:?}", self.0, P::default())
    }

    fn summed(&self, part: P) -> P
    where
        P: Add<Output = P> + Copy,
    {
        part + part + part
    }

    fn labelled(&self, part: &P) -> String
    where
        P: Labelled,
    {
        format!("fancy{} {}", self.0, part.label())
    }
}

trait Framed: Debug {
    type Part: Debug + Clone;

    fn part(&self) -> Self::Part;

    fn framed(&self, shower: &dyn Shower<Self::Part>) -> String;

    fn shower(&self) -> Box<dyn Shower<Self::Part>>;

    fn all(&self, showers: Vec<Box<dyn Shower<Self::Part>>>) -> Vec<String>;
}

trait Framer {
    type Frame<V>: Framed
    where
        V: Debug + Clone + Default;

    fn frame<V: Debug + Clone + Default>(&self, value: V) -> Self::Frame<V>;
}

#[derive(Debug)]
struct Frame<V>(V, u8);

impl<V: Debug + Clone + Default> Framed for Frame<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn framed(&self, shower: &dyn Shower<(V, u8)>) -> String {
        let (left, right) = shower.twice(&self.part());
        format!(
            "<{} {left:?} {right:?} {} {}>",
            shower.show(&self.part()),
            shower.fresh(),
            shower.labelled(&self.part())
        )
    }

    fn shower(&self) -> Box<dyn Shower<(V, u8)>> {
        Box::new(Fancy(self.1))
    }

    fn all(&self, showers: Vec<Box<dyn Shower<(V, u8)>>>) -> Vec<String> {
        showers
            .iter()
            .map(|shower| format!("{} {:?}", shower.fresh(), shower.twice(&self.part()).1))
            .collect()
    }
}

struct Framing(u8);

impl Framer for Framing {
    type Frame<V>
        = Frame<V>
    where
        V: Debug + Clone + Default;

    fn frame<V: Debug + Clone + Default>(&self, value: V) -> Frame<V> {
        Frame(value, self.0)
    }
}

fn frames<F: Framer>(framer: &F) -> String {
    let frame = framer.frame("tile");
    let framed = frame.framed(&Plain);
    let boxed = frame.framed(&*frame.shower());
    let shower = frame.shower();
    let (left, right) = shower.twice(&frame.part());
    let shown = shower.show(&left);
    let all = frame.all(vec![Box::new(Plain), Box::new(Fancy(7)), frame.shower()]);
    format!("{framed} | {boxed} | {shown} {right:?} | {all:?}")
}

fn numbers<F: Framer>(framer: &F) -> String {
    let frame = framer.frame(3_u16);
    let (_, twice) = frame.shower().twice(&frame.part());
    format!("{} | {twice:?}", frame.framed(&Fancy(4)))
}

pub(super) fn bounded_objects() {
    println!("{}", frames(&Framing(2)));
    println!("{}", numbers(&Framing(5)));
    println!("{}", Plain.summed(4_u8));
    println!("{}", Fancy(1).summed(4_u8));
}
