//! A `Cow` of the array handed to generic code by the caller: behind a `&mut` it writes through,
//! in slices, a cell, an option, a struct, a nest, a thread's key, a vector, collections, a lazy
//! cell, and a cell and a lock borrowed through the bound, each lending where it lay.

use std::borrow::Cow;
use std::cell::{LazyCell, RefCell};
use std::collections::btree_map::{Entry as TreeEntry, OccupiedEntry as OccupiedTree};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::panic::Location;
use std::sync::{Mutex, PoisonError};
use std::thread::LocalKey;
use std::vec::IntoIter;

use super::{Lent, address, offset, passed};

/// Where what the value behind `place` lends lies, read before `replacement` is written there.
fn rewritten<Lending: Lent>(place: &mut Lending, replacement: Lending) -> usize {
    let before = place.lent_address();
    *place = replacement;
    before
}

/// Where what each of `lendings` lends lies.
fn each_lent<Lending: Lent>(lendings: &[Lending]) -> Vec<usize> {
    lendings.iter().map(Lent::lent_address).collect()
}

/// Where what the first of `lendings` lends lies once the first two are swapped.
fn swapped_lent<Lending: Lent>(lendings: &mut [Lending]) -> usize {
    lendings.swap(0, 1);
    lendings.first().map_or(0, Lent::lent_address)
}

/// Where what `cell` holds lends lies, read before `replacement` is written into it.
fn celled_lent<Lending: Lent>(cell: &RefCell<Lending>, replacement: Lending) -> usize {
    let before = cell.borrow().lent_address();
    *cell.borrow_mut() = replacement;
    before
}

/// Where what `maybe` holds lends lies, where it holds one.
fn maybe_lent<Lending: Lent>(maybe: Option<Lending>) -> Option<usize> {
    maybe.map(|lending| lending.lent_address())
}

/// Two values of one type parameter.
struct Pair<Held> {
    left: Held,
    right: Held,
}

/// Where what each side of `pair` lends lies.
fn pair_lent<Lending: Lent>(pair: &Pair<Lending>) -> (usize, usize) {
    (pair.left.lent_address(), pair.right.lent_address())
}

/// What makes values of a type parameter, and writes one into a place.
trait Making<Held> {
    fn make(&self) -> Option<Held>;
    fn change(&self, place: &mut Held);
}

/// The values a maker gives, the last first.
struct Keeper<Held> {
    kept: RefCell<Vec<Held>>,
}

impl<Held> Making<Held> for Keeper<Held> {
    fn make(&self) -> Option<Held> {
        self.kept.borrow_mut().pop()
    }

    fn change(&self, place: &mut Held) {
        if let Some(next) = self.kept.borrow_mut().pop() {
            *place = next;
        }
    }
}

/// A trait object that gives back the values of the bound it is made of.
fn making<'held, Lending: Lent + 'held>(
    first: Lending,
    second: Lending,
    third: Lending,
) -> Box<dyn Making<Lending> + 'held> {
    Box::new(Keeper {
        kept: RefCell::new(vec![first, second, third]),
    })
}

/// A value of a type parameter, or a reference to one that holds it one option deeper: each
/// depth is another instantiation, without end.
enum Nest<'held, Held> {
    Flat(Held),
    Deeper(&'held Nest<'held, Option<Held>>),
}

/// `nest` given back, with where what it holds lends lies, where it holds one at its own depth.
fn nest_kept<'held, Lending: Lent>(
    nest: Nest<'held, Lending>,
) -> (Option<usize>, Nest<'held, Lending>) {
    let at = match &nest {
        Nest::Flat(held) => Some(held.lent_address()),
        Nest::Deeper(_) => None,
    };
    (at, nest)
}

/// What `array[2..]` of a nest three deep lends, or none where it is not so.
fn nest_innermost<'held>(nest: &Nest<'held, Cow<'held, [u32]>>) -> Option<&'held [u32]> {
    let Nest::Deeper(Nest::Deeper(Nest::Flat(Some(Some(Cow::Borrowed(lent)))))) = nest else {
        return None;
    };
    Some(*lent)
}

static ROW: [u32; 3] = [4, 5, 6];

thread_local! {
    static KEPT: RefCell<Cow<'static, [u32]>> = RefCell::new(Cow::Borrowed(&ROW));
}

/// Where what the calling thread's value of `key` lends lies.
fn key_lent<Lending: Lent + 'static>(key: &'static LocalKey<RefCell<Lending>>) -> usize {
    key.with_borrow(Lent::lent_address)
}

/// Where what each of `lendings` lends lies, and what `peek`, which shares them with the caller,
/// reads of them while the call runs.
fn each_peeked<Lending: Lent>(
    lendings: &[Lending],
    peek: &dyn Fn() -> String,
) -> (Vec<usize>, String) {
    let at = lendings.iter().map(Lent::lent_address).collect();
    (at, peek())
}

/// Where what the first of `lendings` lends lies, once all but it are dropped and `replacement`
/// pushed after it.
fn replaced_lent<Lending: Lent>(lendings: &mut Vec<Lending>, replacement: Lending) -> usize {
    lendings.truncate(1);
    lendings.push(replacement);
    lendings.first().map_or(0, Lent::lent_address)
}

/// What reads where what the place it is lent lends lies, and writes another over it.
trait Swapping<Held> {
    fn swap_in(&self, place: &mut Held) -> usize;
}

/// The one value a swapper writes.
struct Swapper<Held> {
    next: RefCell<Option<Held>>,
}

impl<Held: Lent> Swapping<Held> for Swapper<Held> {
    fn swap_in(&self, place: &mut Held) -> usize {
        let before = place.lent_address();
        if let Some(next) = self.next.borrow_mut().take() {
            *place = next;
        }
        before
    }
}

/// A trait object of generic code that is lent the caller's values by `&mut`.
fn swapper<'held, Lending: Lent + 'held>(next: Lending) -> Box<dyn Swapping<Lending> + 'held> {
    Box::new(Swapper {
        next: RefCell::new(Some(next)),
    })
}

/// An item of a type, and a reference to one of an option of it, whose item is the type itself:
/// each depth another instantiation, its item another projection.
struct Projected<'held, Held: IntoIterator> {
    item: Option<Held::Item>,
    deeper: Option<&'held Projected<'held, Option<Held>>>,
}

/// `projected` given back, with where what the item it holds lends lies.
fn projected_kept<'held, Lending: Lent>(
    projected: Projected<'held, Vec<Lending>>,
) -> (Option<usize>, Projected<'held, Vec<Lending>>) {
    let at = projected.item.as_ref().map(Lent::lent_address);
    (at, projected)
}

/// A function that makes values of a type parameter, and reads where what one of them lends lies.
trait Producing<Held>: Fn() -> Option<Held> {
    fn produced_at(&self) -> Option<usize>;
}

impl<Held: Lent, Function: Fn() -> Option<Held>> Producing<Held> for Function {
    fn produced_at(&self) -> Option<usize> {
        self().map(|held| held.lent_address())
    }
}

/// A trait object of generic code, called as the function it is.
fn producer<'held, Lending: Lent + Clone + 'held>(
    lending: Lending,
) -> Box<dyn Producing<Lending> + 'held> {
    Box::new(move || Some(lending.clone()))
}

/// Where what the value of `key` in `map` lends lies, and what `peek`, which shares the map with
/// the caller, reads of it while the call runs.
fn mapped_peeked<Lending: Lent>(
    map: &HashMap<u8, Lending>,
    key: u8,
    peek: &dyn Fn() -> String,
) -> (Option<usize>, String) {
    (map.get(&key).map(Lent::lent_address), peek())
}

/// Where what each value of `set` lends lies.
fn set_lent<Lending: Lent>(set: &HashSet<Lending>) -> Vec<usize> {
    set.iter().map(Lent::lent_address).collect()
}

/// Where what the value of `entry` lends lies.
fn occupied_lent<Lending: Lent>(entry: &OccupiedTree<'_, u8, Lending>) -> usize {
    entry.get().lent_address()
}

/// Where what each value `items` has left lends lies, and what `peek`, which shares the iterator
/// with the caller, reads of it while the call runs.
fn left_peeked<Lending: Lent>(
    items: &IntoIter<Lending>,
    peek: &dyn Fn() -> String,
) -> (Vec<usize>, String) {
    let at = items.as_slice().iter().map(Lent::lent_address).collect();
    (at, peek())
}

/// What changes a value of a type parameter in place, and reads where it lent from before.
trait Changing<Held> {
    fn change(&self, place: &mut Held) -> usize;
}

/// The one value a rewriter writes through the `&mut` it is lent.
struct Rewriter<Held> {
    next: RefCell<Option<Held>>,
}

impl<Lending: Lent> Changing<&mut Lending> for Rewriter<Lending> {
    fn change(&self, place: &mut &mut Lending) -> usize {
        let before = place.lent_address();
        if let Some(next) = self.next.borrow_mut().take() {
            **place = next;
        }
        before
    }
}

/// A changer of a type parameter, beside a reference to one of an option of it: each depth
/// another instantiation.
struct Changers<'held, Held> {
    changer: Box<dyn Changing<Held> + 'held>,
    deeper: Option<&'held Changers<'held, Option<Held>>>,
}

/// Changers generic code makes, whose changer is lent a `&mut` of the caller's through a `&mut`.
fn changers<'held, Lending: Lent + 'held>(next: Lending) -> Changers<'held, &'held mut Lending> {
    Changers {
        changer: Box::new(Rewriter {
            next: RefCell::new(Some(next)),
        }),
        deeper: None,
    }
}

/// Where what `lazy` holds lends lies, forced through the bound.
fn lazily_lent<Lending: Lent, Make: FnOnce() -> Lending>(lazy: &LazyCell<Lending, Make>) -> usize {
    lazy.lent_address()
}

/// Whether `peek` finds `cell` borrowed while it is mutably borrowed through the bound, and where
/// what it holds lends lies.
fn borrowed_through<Lending: Lent>(
    cell: &RefCell<Lending>,
    peek: &dyn Fn() -> bool,
) -> (bool, usize) {
    let held = cell.borrow_mut();
    (peek(), held.lent_address())
}

/// Whether `cell` refuses a mutable borrow through the bound.
fn borrow_refused<Lending: Lent>(cell: &RefCell<Lending>) -> bool {
    cell.try_borrow_mut().is_err()
}

/// Whether `peek` finds `lock` locked while it is locked through the bound, and where what it
/// holds lends lies.
fn locked_through<Lending: Lent>(lock: &Mutex<Lending>, peek: &dyn Fn() -> bool) -> (bool, usize) {
    let held = lock.lock().unwrap_or_else(PoisonError::into_inner);
    (peek(), held.lent_address())
}

/// Each way the caller hands generic code a `Cow` of `array`, read where it lends.
pub(super) fn cases<'array>(array: &'array [u32; 3], ranged: Cow<'array, [u32]>) {
    let first = address(&array[0]);
    let mut rewriting = Cow::from(&array[1..]);
    let before = rewritten(&mut rewriting, Cow::from(&array[2..]));
    println!(
        "{} {} {rewriting:?}",
        before - first,
        offset(&rewriting, first),
    );
    let row = [Cow::from(&array[..]), Cow::from(&array[2..])];
    println!(
        "{:?} {row:?}",
        each_lent(&row)
            .iter()
            .map(|at| at - first)
            .collect::<Vec<_>>(),
    );
    let mut swapping = [Cow::from(&array[1..]), Cow::from(&array[2..])];
    let top = swapped_lent(&mut swapping);
    println!(
        "{} {:?} {swapping:?}",
        top - first,
        swapping
            .iter()
            .map(|cow| offset(cow, first))
            .collect::<Vec<_>>(),
    );
    let cell = RefCell::new(Cow::from(&array[..]));
    let held_at = celled_lent(&cell, Cow::from(&array[1..]));
    println!(
        "{} {} {:?}",
        held_at - first,
        offset(&cell.borrow(), first),
        cell.borrow(),
    );
    println!(
        "{:?} {:?}",
        maybe_lent(Some(Cow::from(&array[2..]))).map(|at| at - first),
        maybe_lent::<Cow<'_, [u32]>>(None),
    );
    let pair = Pair {
        left: Cow::from(&array[1..]),
        right: Cow::from(&array[..]),
    };
    let (left_at, right_at) = pair_lent(&pair);
    println!(
        "{} {} {:?} {:?}",
        left_at - first,
        right_at - first,
        pair.left,
        pair.right,
    );
    let maker = making(
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
    );
    let made = maker.make();
    let mut slot = Cow::from(&array[..]);
    maker.change(&mut slot);
    println!(
        "{:?} {} {made:?} {slot:?}",
        made.as_ref().map(|cow| offset(cow, first)),
        offset(&slot, first),
    );
    let innermost = Nest::Flat(Some(Some(Cow::from(&array[2..]))));
    let middle = Nest::Deeper(&innermost);
    let (deep_at, outer) = nest_kept(Nest::Deeper(&middle));
    let (flat_at, _) = nest_kept(Nest::Flat(Cow::from(&array[1..])));
    println!(
        "{deep_at:?} {:?} {:?}",
        nest_innermost(&outer).map(|lent| address(lent) - first),
        flat_at.map(|at| at - first),
    );
    let row_start = address(&ROW[0]);
    println!(
        "{} {}",
        key_lent(&KEPT) - row_start,
        KEPT.with_borrow(|cow| format!("{} {cow:?}", offset(cow, row_start))),
    );
    let given = passed(ranged);
    println!("{} {given:?}", address(&*given) - first);
    let peeked = [Cow::from(&array[1..]), Cow::from(&array[..])];
    let (peeked_at, seen) = each_peeked(&peeked, &|| format!("{:?}", peeked.first()));
    println!(
        "{:?} {seen}",
        peeked_at.iter().map(|at| at - first).collect::<Vec<_>>(),
    );
    let mut replacing = vec![
        Cow::from(&array[2..]),
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
    ];
    let replaced_at = replaced_lent(&mut replacing, Cow::Owned(vec![7]));
    println!(
        "{} {:?} {replacing:?}",
        replaced_at - first,
        replacing.first().map(|cow| offset(cow, first)),
    );
    let swapping = swapper(Cow::from(&array[2..]));
    let mut swapped = Cow::from(&array[1..]);
    let swapped_from = swapping.swap_in(&mut swapped);
    println!(
        "{} {} {swapped:?}",
        swapped_from - first,
        offset(&swapped, first),
    );
    let inner: Projected<'_, Option<Vec<Cow<'_, [u32]>>>> = Projected {
        item: Some(vec![Cow::from(&array[2..])]),
        deeper: None,
    };
    let (item_at, kept) = projected_kept(Projected {
        item: Some(Cow::from(&array[1..])),
        deeper: Some(&inner),
    });
    println!(
        "{:?} {:?} {:?}",
        item_at.map(|at| at - first),
        kept.item,
        kept.deeper
            .and_then(|deeper| deeper.item.as_ref())
            .and_then(|row| row.first())
            .map(|cow| offset(cow, first)),
    );
    let produce = producer(Cow::from(&array[2..]));
    let produced = produce();
    println!(
        "{:?} {:?} {produced:?}",
        produce.produced_at().map(|at| at - first),
        produced.as_ref().map(|cow| offset(cow, first)),
    );
    shared_holders(array);
    let mut rewritten = Cow::from(&array[..]);
    let rewriting = changers(Cow::<[u32]>::Owned(vec![7]));
    let shallow = rewriting.deeper.is_none();
    let mut place = &mut rewritten;
    let rewritten_from = rewriting.changer.change(&mut place);
    drop(rewriting);
    println!("{} {shallow} {rewritten:?}", rewritten_from - first);
    let lazy = LazyCell::new(
        #[track_caller]
        || {
            println!("forced {}", Location::caller());
            Cow::from(&array[1..])
        },
    );
    println!("{}", lazily_lent(&lazy) - first);
    let celled = RefCell::new(Cow::from(&array[2..]));
    let (refused, celled_at) = borrowed_through(&celled, &|| celled.try_borrow().is_err());
    let held = celled.borrow();
    let refused_mut = borrow_refused(&celled);
    drop(held);
    let locked = Mutex::new(Cow::from(&array[1..]));
    let (lock_refused, locked_at) = locked_through(&locked, &|| locked.try_lock().is_err());
    println!(
        "{refused} {} {refused_mut} {} {lock_refused} {}",
        celled_at - first,
        borrow_refused(&celled),
        locked_at - first,
    );
}

/// A map, a set, an entry and an iterator of `Cow`s of `array`, each shared with generic code.
fn shared_holders(array: &[u32; 3]) {
    let first = address(&array[0]);
    let mut mapped = HashMap::new();
    mapped.insert(1u8, Cow::from(&array[1..]));
    let (mapped_at, mapped_seen) = mapped_peeked(&mapped, 1, &|| format!("{:?}", mapped.get(&1)));
    let set = HashSet::from([Cow::from(&array[2..])]);
    let mut tree = BTreeMap::from([(2u8, Cow::from(&array[2..]))]);
    let tree_at = match tree.entry(2) {
        TreeEntry::Occupied(entry) => Some(occupied_lent(&entry) - first),
        TreeEntry::Vacant(_) => None,
    };
    let mut items = vec![Cow::from(&array[..]), Cow::from(&array[1..])].into_iter();
    let skipped = items.next().map(|cow| offset(&cow, first));
    let (left_at, left_seen) = left_peeked(&items, &|| format!("{:?}", items.as_slice()));
    println!(
        "{:?} {mapped_seen} {:?} {tree_at:?} {skipped:?} {:?} {left_seen}",
        mapped_at.map(|at| at - first),
        set_lent(&set)
            .iter()
            .map(|at| at - first)
            .collect::<Vec<_>>(),
        left_at.iter().map(|at| at - first).collect::<Vec<_>>(),
    );
}
