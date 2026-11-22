//! Covers: fixtures::associated_default_records.
//! The bounds of an associated type generic over a parameter of its own, met through the
//! where-clauses it declares of it, used in generic code: the record of each is made of the
//! records of what the use gives the parameter, of an impl that takes the trait's default and of
//! one that writes its own.

use std::fmt::Debug;

trait Labelled<Tag: Clone + Debug> {
    type Pair<Value>: Clone + Debug
        = (Tag, Value)
    where
        Value: Clone + Debug;

    fn tag(&self) -> Tag;
}

struct Tagged<Name, Count>(Name, Count);

impl<Name: Clone + Debug, Count> Labelled<Name> for Tagged<Name, Count> {
    fn tag(&self) -> Name {
        self.0.clone()
    }
}

struct Listed;

impl Labelled<u8> for Listed {
    type Pair<Value>
        = Vec<Value>
    where
        Value: Clone + Debug;

    fn tag(&self) -> u8 {
        9
    }
}

fn shown<Paired: Labelled<Tag>, Tag: Clone + Debug>(pair: &Paired::Pair<u16>) -> String {
    format!("{:?}", pair.clone())
}

fn shown_at<Paired: Labelled<Tag>, Tag: Clone + Debug, Value: Clone + Debug>(
    pair: &Paired::Pair<Value>,
) -> String {
    format!("{:?}", pair.clone())
}

pub fn main() {
    let tagged = Tagged(String::from("name"), 4_u8);
    let pair: <Tagged<String, u8> as Labelled<String>>::Pair<u16> = (tagged.tag(), 7);
    let listed: <Listed as Labelled<u8>>::Pair<u16> = vec![1, 2, Listed.tag().into()];
    let texts: <Tagged<String, u8> as Labelled<String>>::Pair<&str> = (tagged.tag(), "text");
    println!(
        "{} {} {} {}",
        shown::<Tagged<String, u8>, String>(&pair),
        shown::<Listed, u8>(&listed),
        shown_at::<Tagged<String, u8>, String, &str>(&texts),
        tagged.1
    );
}
