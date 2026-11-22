//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's
//! whose trait's method has a bound of its own by `IntoIterator` on its parameter, which names the
//! trait's associated type, and gives what that leaves open: called by the impl on an object
//! generic code makes, and by generic code on one the impl gives back.

use std::fmt::Debug;

trait Picker<P> {
    fn name(&self) -> String;

    fn first(&self, part: P) -> Option<P::Item>
    where
        P: IntoIterator;
}

struct Front;

impl<P> Picker<P> for Front {
    fn name(&self) -> String {
        "front".to_owned()
    }

    fn first(&self, part: P) -> Option<P::Item>
    where
        P: IntoIterator,
    {
        part.into_iter().next()
    }
}

struct Skipping(usize);

impl<P> Picker<P> for Skipping {
    fn name(&self) -> String {
        format!("skipping {}", self.0)
    }

    fn first(&self, part: P) -> Option<P::Item>
    where
        P: IntoIterator,
    {
        part.into_iter().nth(self.0)
    }
}

trait Picked: Debug {
    type Part: Debug + Clone + IntoIterator;

    fn part(&self) -> Self::Part;

    fn picked(&self, picker: &dyn Picker<Self::Part>) -> String;

    fn picker(&self) -> Box<dyn Picker<Self::Part>>;
}

trait Pick {
    type Picks<V>: Picked
    where
        V: Debug + Clone;

    fn picks<V: Debug + Clone>(&self, value: V) -> Self::Picks<V>;
}

#[derive(Debug)]
struct Row<V>(V, usize);

impl<V: Debug + Clone> Picked for Row<V> {
    type Part = Vec<(V, usize)>;

    fn part(&self) -> Vec<(V, usize)> {
        (0..3).map(|index| (self.0.clone(), index)).collect()
    }

    fn picked(&self, picker: &dyn Picker<Vec<(V, usize)>>) -> String {
        format!("{} {:?}", picker.name(), picker.first(self.part()))
    }

    fn picker(&self) -> Box<dyn Picker<Vec<(V, usize)>>> {
        Box::new(Skipping(self.1))
    }
}

struct Rows(usize);

impl Pick for Rows {
    type Picks<V>
        = Row<V>
    where
        V: Debug + Clone;

    fn picks<V: Debug + Clone>(&self, value: V) -> Row<V> {
        Row(value, self.0)
    }
}

fn picks<P: Pick>(pick: &P) -> String {
    let row = pick.picks('r');
    let front = row.picked(&Front);
    let skipping = row.picked(&Skipping(2));
    let picker = row.picker();
    let given = picker.first(row.part()).is_some();
    let again = row.picked(&*row.picker());
    format!("{front} | {skipping} | {again} | {} {given}", picker.name())
}

pub(super) fn glued_objects() {
    println!("{}", picks(&Rows(1)));
    println!("{}", picks(&Rows(5)));
}
