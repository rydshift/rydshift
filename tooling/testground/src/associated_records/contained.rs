//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's
//! whose trait's methods have bounds of their own on its parameter, which holds the trait's
//! associated type inside another type: a vector, an option, a box, an array and a result, and a
//! struct of the crate's, and objects held by a struct of the crate's, handed and given back, each
//! bound met by the standard library's traits and by one of the crate's, called by the impl on
//! objects generic code makes and by generic code on objects the impl makes.

use std::fmt::Debug;

trait Counted {
    fn counted(&self) -> String;
}

impl<V: Debug> Counted for Vec<V> {
    fn counted(&self) -> String {
        format!("{} items, first {:?}", self.len(), self.first())
    }
}

impl<V: Debug> Counted for Option<V> {
    fn counted(&self) -> String {
        format!("present {}", self.is_some())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Wrapped<P>(P, u8);

impl<P: Debug> Counted for Wrapped<P> {
    fn counted(&self) -> String {
        format!("wrapped {:?} by {}", self.0, self.1)
    }
}

trait Viewer<P> {
    fn view(&self, part: &P) -> String;

    fn copies(&self, part: &P) -> (P, P)
    where
        P: Clone;

    fn blank(&self) -> String
    where
        P: Default + Debug;

    fn counted(&self, part: &P) -> String
    where
        P: Counted;

    fn same(&self, left: &P, right: &P) -> bool
    where
        P: PartialEq;
}

struct Flat;

impl<P: Debug> Viewer<P> for Flat {
    fn view(&self, part: &P) -> String {
        format!("flat {part:?}")
    }

    fn copies(&self, part: &P) -> (P, P)
    where
        P: Clone,
    {
        println!("flat copies {part:?}");
        (part.clone(), part.clone())
    }

    fn blank(&self) -> String
    where
        P: Default + Debug,
    {
        format!("flat blank {:?}", P::default())
    }

    fn counted(&self, part: &P) -> String
    where
        P: Counted,
    {
        format!("flat {}", part.counted())
    }

    fn same(&self, left: &P, right: &P) -> bool
    where
        P: PartialEq,
    {
        left == right
    }
}

struct Tall(u8);

impl<P: Debug> Viewer<P> for Tall {
    fn view(&self, part: &P) -> String {
        format!("tall{} {part:?}", self.0)
    }

    fn copies(&self, part: &P) -> (P, P)
    where
        P: Clone,
    {
        println!("tall{} copies {part:?}", self.0);
        (part.clone(), part.clone())
    }

    fn blank(&self) -> String
    where
        P: Default + Debug,
    {
        format!("tall{} blank {:?}", self.0, P::default())
    }

    fn counted(&self, part: &P) -> String
    where
        P: Counted,
    {
        format!("tall{} {}", self.0, part.counted())
    }

    fn same(&self, left: &P, right: &P) -> bool
    where
        P: PartialEq,
    {
        left != right
    }
}

/// A viewer held beside the part it views.
struct Viewing<P> {
    viewer: Box<dyn Viewer<P>>,
    part: P,
}

trait Contained: Debug {
    type Part: Debug + Clone + PartialEq + Default;

    fn part(&self) -> Self::Part;

    fn listed(&self, viewer: &dyn Viewer<Vec<Self::Part>>) -> String;

    fn maybe(&self, viewer: &dyn Viewer<Option<Self::Part>>) -> String;

    fn boxed(&self, viewer: Box<dyn Viewer<Box<Self::Part>>>) -> String;

    fn paired(&self, viewer: &dyn Viewer<[Self::Part; 2]>) -> String;

    fn resulted(&self, viewer: &dyn Viewer<Result<Self::Part, u8>>) -> String;

    fn wrapped(&self, viewer: &dyn Viewer<Wrapped<Self::Part>>) -> String;

    fn lister(&self) -> Box<dyn Viewer<Vec<Self::Part>>>;

    fn viewing(&self, viewing: Viewing<Self::Part>) -> String;

    fn made(&self) -> Viewing<Self::Part>;
}

trait Container {
    type Held<V>: Contained
    where
        V: Debug + Clone + PartialEq + Default;

    fn hold<V: Debug + Clone + PartialEq + Default>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V, u8);

impl<V: Debug + Clone + PartialEq + Default> Contained for Holder<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn listed(&self, viewer: &dyn Viewer<Vec<(V, u8)>>) -> String {
        let parts = vec![self.part(), (V::default(), 0)];
        let (left, right) = viewer.copies(&parts);
        format!(
            "[{} {} {} {} {}]",
            viewer.view(&left),
            viewer.blank(),
            viewer.counted(&right),
            viewer.same(&left, &right),
            right.len()
        )
    }

    fn maybe(&self, viewer: &dyn Viewer<Option<(V, u8)>>) -> String {
        let (left, right) = viewer.copies(&Some(self.part()));
        format!(
            "[{} {} {} {}]",
            viewer.view(&left),
            viewer.blank(),
            viewer.counted(&None),
            viewer.same(&left, &right)
        )
    }

    fn boxed(&self, viewer: Box<dyn Viewer<Box<(V, u8)>>>) -> String {
        let (left, right) = viewer.copies(&Box::new(self.part()));
        format!(
            "[{} {} {}]",
            viewer.view(&left),
            viewer.blank(),
            viewer.same(&left, &right)
        )
    }

    fn paired(&self, viewer: &dyn Viewer<[(V, u8); 2]>) -> String {
        let (left, right) = viewer.copies(&[self.part(), (V::default(), 1)]);
        format!(
            "[{} {} {}]",
            viewer.view(&right),
            viewer.blank(),
            viewer.same(&left, &right)
        )
    }

    fn resulted(&self, viewer: &dyn Viewer<Result<(V, u8), u8>>) -> String {
        let (left, _) = viewer.copies(&Ok(self.part()));
        format!(
            "[{} {} {}]",
            viewer.view(&left),
            viewer.view(&Err(self.1)),
            viewer.same(&left, &Err(4))
        )
    }

    fn wrapped(&self, viewer: &dyn Viewer<Wrapped<(V, u8)>>) -> String {
        let (left, right) = viewer.copies(&Wrapped(self.part(), 6));
        format!(
            "[{} {} {} {}]",
            viewer.view(&left),
            viewer.blank(),
            viewer.counted(&right),
            viewer.same(&left, &right)
        )
    }

    fn lister(&self) -> Box<dyn Viewer<Vec<(V, u8)>>> {
        Box::new(Tall(self.1))
    }

    fn viewing(&self, viewing: Viewing<(V, u8)>) -> String {
        let (left, _) = viewing.viewer.copies(&viewing.part);
        format!(
            "[{} {} {}]",
            viewing.viewer.view(&left),
            viewing.viewer.blank(),
            viewing.viewer.same(&left, &self.part())
        )
    }

    fn made(&self) -> Viewing<(V, u8)> {
        Viewing {
            viewer: Box::new(Tall(self.1)),
            part: self.part(),
        }
    }
}

struct Holding(u8);

impl Container for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone + PartialEq + Default;

    fn hold<V: Debug + Clone + PartialEq + Default>(&self, value: V) -> Holder<V> {
        Holder(value, self.0)
    }
}

fn contained<C: Container>(container: &C) -> String {
    let held = container.hold("tile");
    let listed = held.listed(&Flat);
    let maybe = held.maybe(&Tall(3));
    let boxed = held.boxed(Box::new(Flat));
    let paired = held.paired(&Tall(4));
    let resulted = held.resulted(&Flat);
    let wrapped = held.wrapped(&Tall(5));
    format!("{listed} | {maybe} | {boxed} | {paired} | {resulted} | {wrapped}")
}

fn given<C: Container>(container: &C) -> String {
    let held = container.hold(7_u16);
    let lister = held.lister();
    let parts = vec![held.part(), held.part()];
    let (left, right) = lister.copies(&parts);
    let viewed = held.viewing(Viewing {
        viewer: Box::new(Flat),
        part: held.part(),
    });
    let made = held.made();
    let (copied, _) = made.viewer.copies(&made.part);
    format!(
        "{} {} {} {} | {viewed} | {} {}",
        lister.view(&left),
        lister.blank(),
        lister.counted(&right),
        lister.same(&left, &right),
        made.viewer.view(&copied),
        made.viewer.same(&copied, &made.part)
    )
}

pub(super) fn contained_objects() {
    println!("{}", contained(&Holding(2)));
    println!("{}", given(&Holding(9)));
}
