//! Covers: fixtures::associated_default_records, fixtures::associated_through_parameters,
//! fixtures::associated_standard_bounds, fixtures::associated_held_projections,
//! fixtures::associated_iterated_bounds, fixtures::associated_crate_bounds,
//! fixtures::associated_laid_bounds, fixtures::associated_open_items,
//! fixtures::associated_object_requirements, fixtures::associated_kept_destructors,
//! fixtures::associated_constant_records, fixtures::associated_bounded_objects,
//! fixtures::associated_open_projections, fixtures::associated_glued_objects,
//! fixtures::associated_contained_objects, fixtures::associated_mutated_places,
//! fixtures::associated_shaped_bounds, fixtures::associated_refixed_objects,
//! fixtures::associated_returned_places, fixtures::associated_walked_bounds,
//! fixtures::associated_nested_places, fixtures::associated_backed_bounds,
//! fixtures::associated_charted_places, fixtures::associated_chained_equalities,
//! fixtures::associated_defaulted_methods.
//! Values of associated types generic over a parameter of their own, reached through type
//! parameters: handed to generic code and given back, their layouts read there, and their bounds,
//! met through the where-clauses the type declares of its parameter, used there, of an impl that
//! takes the trait's default and of one that writes its own, by the standard library's traits
//! beyond cloning and formatting too (`standard.rs`), by the iterator traits (`iterated.rs`), and
//! leaving their items open (`opened.rs`), and by a trait of the crate's whose methods fix their
//! bounds by its associated type and take it inside types of the crate's (`crated.rs`), inside
//! trait objects of the crate's (`objected.rs`), of a trait whose methods have bounds of their own
//! (`bounded.rs`), one of which gives what its bound leaves open (`glued.rs`), whose parameter
//! holds the associated type inside another type, or which a type of the crate's holds
//! (`contained.rs`), whose places are changed in place as the other side holds them
//! (`mutated.rs`), through a `&mut` the requirement gives back (`returned.rs`) or through a
//! `&mut` of vectors nested in one an object's method takes or gives (`nested.rs`) or of maps and
//! sets of it (`charted.rs`), whose bounds
//! fix a witness at a type of the crate's holding the parameter or are by a trait whose own
//! method is bounded (`refixed.rs`) or by the iterator traits at a type holding the parameter
//! (`walked.rs`), `DoubleEndedIterator` and `ExactSizeIterator` among them (`backed.rs`), inside
//! types that keep their
//! destructors (`kept.rs`), inside types generic at a constant or holding a projection (`shaped.rs`), and holding the item of an associated type its
//! bound by `IntoIterator` leaves open (`bagged.rs`); one held by a type generic code holds as the
//! impl of a bound of a parameter holds its `Self` (`held.rs`); and those whose impls' proofs of
//! their bounds read the layouts of what the type's own parameters build, which each use of a
//! bound hands (`laid.rs`), and of a projection of the impl's parameter at them, which the
//! program's table holds (`mixed.rs`); and one whose associated type's bound fixes another's at
//! the first's own, as serde's serializers are, or whose supertrait is fixed so (`chained.rs`); and
//! a provided method generic over a bound whose associated type it returns, through an impl that
//! takes the default, as serde's `deserialize_in_place` is (`defaulted.rs`).

use std::fmt::Debug;

mod backed;
mod bagged;
mod bounded;
mod chained;
mod charted;
mod contained;
mod crated;
mod defaulted;
mod glued;
mod held;
mod iterated;
mod kept;
mod laid;
mod mixed;
mod mutated;
mod nested;
mod objected;
mod opened;
mod refixed;
mod returned;
mod shaped;
mod standard;
mod walked;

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

trait Combined {
    type Output<U>;

    fn combined<U>(&self) -> usize;
}

struct Holder<T>(T);

impl<T> Combined for Holder<T> {
    type Output<U> = (T, U);

    fn combined<U>(&self) -> usize {
        std::mem::size_of::<Self::Output<U>>()
    }
}

fn layout_through_a_parameter<C: Combined>() -> usize {
    std::mem::size_of::<C::Output<u8>>()
}

fn value_through_a_parameter<C: Combined>(value: C::Output<u8>) -> C::Output<u8> {
    value
}

fn through_parameters() {
    let given = value_through_a_parameter::<Holder<String>>((String::from("held"), 3));
    println!(
        "{given:?} {} {} {}",
        layout_through_a_parameter::<Holder<u32>>(),
        Holder(1_u16).combined::<u64>(),
        Holder(1_u8).0
    );
}

pub fn main() {
    through_parameters();
    standard::standard_bounds();
    held::held_projections();
    iterated::iterated_bounds();
    crated::crate_bounds();
    laid::laid_bounds();
    mixed::shaped_bounds();
    opened::open_items();
    objected::object_requirements();
    kept::kept_destructors();
    shaped::constant_records();
    bounded::bounded_objects();
    bagged::open_projections();
    glued::glued_objects();
    contained::contained_objects();
    mutated::mutated_places();
    refixed::refixed_objects();
    returned::returned_places();
    walked::walked_bounds();
    nested::nested_places();
    charted::charted_places();
    backed::backed_bounds();
    chained::chained_equalities();
    defaulted::defaulted_methods();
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
