//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give a type of the crate's that holds
//! the item of the trait's associated type by its bound by `IntoIterator`, which leaves the item
//! open: given back, taken apart and made again in generic code, and handed back.

use std::fmt::Debug;

/// A type of the crate's that holds a projection of its parameter.
#[derive(Debug)]
struct Listed<C: IntoIterator> {
    items: C,
    first: Option<C::Item>,
    tag: u8,
}

trait Bagged: Debug {
    type Bag: Debug + Clone + IntoIterator;

    fn listed(&self) -> Listed<Self::Bag>;

    fn unlisted(&self, listed: Listed<Self::Bag>) -> String;
}

trait Bagger {
    type Bagging<V>: Bagged
    where
        V: Debug + Clone;

    fn bagging<V: Debug + Clone>(&self, value: V) -> Self::Bagging<V>;
}

#[derive(Debug)]
struct Sack<V>(V, u8);

impl<V: Debug + Clone> Bagged for Sack<V> {
    type Bag = Vec<(V, u8)>;

    fn listed(&self) -> Listed<Vec<(V, u8)>> {
        let items = vec![(self.0.clone(), self.1), (self.0.clone(), 9)];
        Listed {
            first: items.last().cloned(),
            items,
            tag: self.1,
        }
    }

    fn unlisted(&self, listed: Listed<Vec<(V, u8)>>) -> String {
        format!("{listed:?} {}", listed.items.len())
    }
}

struct Bagging(u8);

impl Bagger for Bagging {
    type Bagging<V>
        = Sack<V>
    where
        V: Debug + Clone;

    fn bagging<V: Debug + Clone>(&self, value: V) -> Sack<V> {
        Sack(value, self.0)
    }
}

fn bags<B: Bagger>(bagger: &B) -> String {
    let sack = bagger.bagging('s');
    let Listed { items, first, tag } = sack.listed();
    let shown = format!("{items:?}");
    let again = sack.unlisted(Listed {
        items: items.clone(),
        first,
        tag: tag.wrapping_add(1),
    });
    let emptied = sack.unlisted(Listed {
        items,
        first: None,
        tag,
    });
    let given = sack.listed();
    let count = given.items.clone().into_iter().count();
    format!(
        "{shown} {tag} | {again} | {emptied} | {count} {}",
        sack.unlisted(given)
    )
}

pub(super) fn open_projections() {
    println!("{}", bags(&Bagging(4)));
    println!("{}", bags(&Bagging(6)));
}
