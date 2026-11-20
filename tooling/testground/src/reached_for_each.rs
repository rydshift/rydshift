//! Covers: fixtures::for_each_reached.
//!
//! An iterator's own `for_each`, which the standard library's consumers reach where they call it:
//! the tuple of collections and `unzip`, `()`, `String`'s extends of each kind of text, a hash
//! map's, a B-tree's, a list's and a path's; not `partition`, which folds, nor a set's, which maps
//! its items first, nor a vector's, which steps them. Each own `for_each`, `size_hint` and `next`
//! that tracks its caller panics where the library calls it, the platform strings' and the
//! formatters' `entries` stepping theirs.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::panic::Location;
use std::path::PathBuf;

/// Gives what it holds, and says so where its own `for_each` is reached.
pub struct Visited<T>(std::vec::IntoIter<T>);

pub fn visited<T>(items: Vec<T>) -> Visited<T> {
    Visited(items.into_iter())
}

impl<T> Iterator for Visited<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
    fn for_each<F: FnMut(T)>(self, visit: F) {
        println!("own for_each");
        self.0.for_each(visit);
    }
}

/// Its own `for_each` panics where it is called.
pub struct ForEachPanics<T>(pub Vec<T>);

impl<T> Iterator for ForEachPanics<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }
    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where the library calls its own `for_each`"
    )]
    fn for_each<F: FnMut(T)>(self, _visit: F) {
        panic!("for_each called at {}", Location::caller());
    }
}

/// Its own `size_hint` panics where it is called.
pub struct HintPanics<T>(pub Vec<T>);

impl<T> Iterator for HintPanics<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }
    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where the library calls its own `size_hint`"
    )]
    fn size_hint(&self) -> (usize, Option<usize>) {
        panic!("size_hint called at {}", Location::caller());
    }
}

/// Its own `next` panics where it is called.
pub struct NextPanics<T>(pub Vec<T>);

impl<T> Iterator for NextPanics<T> {
    type Item = T;
    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where the library calls its own `next`"
    )]
    fn next(&mut self) -> Option<T> {
        panic!("next called at {} of {}", Location::caller(), self.0.len());
    }
}

/// A formatter's builder of each kind, handed an iterator whose `next` panics.
pub enum Entries {
    List,
    Set,
    Map,
}

impl fmt::Debug for Entries {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Entries::List => formatter
                .debug_list()
                .entries(NextPanics(vec![1_u32]))
                .finish(),
            Entries::Set => formatter
                .debug_set()
                .entries(NextPanics(vec![1_u32]))
                .finish(),
            Entries::Map => formatter
                .debug_map()
                .entries(NextPanics(vec![(1_u32, 2_u32)]))
                .finish(),
        }
    }
}

pub fn main() {
    let (left, right): (Vec<u32>, Vec<u32>) = visited(vec![(1, 2), (3, 4)]).unzip();
    println!("unzip {left:?} {right:?}");
    let mut pair = (Vec::new(), String::new());
    pair.extend(visited(vec![(1_u32, 'a'), (2, 'b')]));
    println!("pair {pair:?}");
    let mut unit = ();
    unit.extend(visited(vec![(), ()]));
    let () = visited(vec![()]).collect();
    let mut text = String::new();
    text.extend(visited(vec!['a', 'b']));
    text.extend(visited(vec!["c", "d"]));
    text.extend(visited(vec![String::from("e")]));
    text.extend(visited(vec![Box::<str>::from("f")]));
    text.extend(visited(vec![
        Cow::Borrowed("g"),
        Cow::Owned(String::from("h")),
    ]));
    println!("text {text}");
    let collected = visited(vec![String::from("i"), String::from("j")]).collect::<String>();
    println!("collected {collected}");
    let mut map = HashMap::new();
    map.extend(visited(vec![(1_u32, 2_u32)]));
    map.extend(visited(vec![(3_u32, 4_u32)]));
    println!("map {}", map.len());
    let mut tree = BTreeMap::new();
    tree.extend(visited(vec![(1_u32, 2_u32)]));
    let mut ordered = BTreeSet::new();
    ordered.extend(visited(vec![3_u32]));
    let mut list = LinkedList::new();
    list.extend(visited(vec![4_u32]));
    println!("tree {tree:?} {ordered:?} {list:?}");
    let mut path = PathBuf::from("root");
    path.extend(visited(vec!["a", "b"]));
    println!("path {}", path.display());
    // An `Extend` of references steps what it is handed through an adapter, whose `for_each`
    // reaches none of the iterator's.
    let held = [7_u32, 8];
    let mut referenced: BTreeSet<u32> = BTreeSet::new();
    referenced.extend(visited(held.iter().collect()));
    let mut text_of = String::new();
    text_of.extend(visited(vec![&'k']));
    let pairs = [(1_u32, 2_u32)];
    let mut mapped: BTreeMap<u32, u32> = BTreeMap::new();
    mapped.extend(visited(
        pairs.iter().map(|(key, value)| (key, value)).collect(),
    ));
    println!("referenced {referenced:?} {text_of} {mapped:?}");
    // These step or fold, and reach no `for_each` of the iterator's.
    let (even, odd): (Vec<u32>, Vec<u32>) =
        visited(vec![1, 2, 3]).partition(|value| value % 2 == 0);
    let mut set = HashSet::new();
    set.extend(visited(vec![5_u32]));
    let mut vector = Vec::new();
    vector.extend(visited(vec![6_u32]));
    println!("quiet {even:?} {odd:?} {} {vector:?}", set.len());
}

pub fn panic_case_unzip_for_each() {
    let _pairs: (Vec<u32>, Vec<u32>) = ForEachPanics(vec![(1, 2)]).unzip();
}

pub fn panic_case_tuple_extend_size_hint() {
    let mut pair = (Vec::new(), Vec::new());
    pair.extend(HintPanics(vec![(1_u32, 2_u32)]));
}

pub fn panic_case_unit_extend_for_each() {
    let mut unit = ();
    unit.extend(ForEachPanics(vec![()]));
}

pub fn panic_case_unit_collect_for_each() {
    let () = ForEachPanics(vec![()]).collect();
}

pub fn panic_case_string_chars_size_hint() {
    let _text = HintPanics(vec!['a']).collect::<String>();
}

pub fn panic_case_string_chars_for_each() {
    let mut text = String::new();
    text.extend(ForEachPanics(vec!['a']));
}

pub fn panic_case_string_strs_for_each() {
    let mut text = String::new();
    text.extend(ForEachPanics(vec!["a"]));
}

pub fn panic_case_string_boxes_for_each() {
    let mut text = String::new();
    text.extend(ForEachPanics(vec![Box::<str>::from("a")]));
}

pub fn panic_case_string_strings_for_each() {
    let mut text = String::new();
    text.extend(ForEachPanics(vec![String::from("a")]));
}

pub fn panic_case_string_cows_for_each() {
    let mut text = String::new();
    text.extend(ForEachPanics(vec![Cow::Borrowed("a")]));
}

pub fn panic_case_hash_map_size_hint() {
    let mut map = HashMap::new();
    map.extend(HintPanics(vec![(1_u32, 2_u32)]));
}

pub fn panic_case_held_hash_map_size_hint() {
    let mut map = HashMap::from([(0_u32, 0_u32)]);
    map.extend(HintPanics(vec![(1_u32, 2_u32)]));
}

pub fn panic_case_hash_map_for_each() {
    let mut map = HashMap::new();
    map.extend(ForEachPanics(vec![(1_u32, 2_u32)]));
}

pub fn panic_case_btree_map_for_each() {
    let mut map = BTreeMap::new();
    map.extend(ForEachPanics(vec![(1_u32, 2_u32)]));
}

pub fn panic_case_btree_set_for_each() {
    let mut set = BTreeSet::new();
    set.extend(ForEachPanics(vec![1_u32]));
}

pub fn panic_case_linked_list_for_each() {
    let mut list = LinkedList::new();
    list.extend(ForEachPanics(vec![1_u32]));
}

pub fn panic_case_path_buf_for_each() {
    let mut path = PathBuf::new();
    path.extend(ForEachPanics(vec!["a"]));
}

pub fn panic_case_os_string_extend_strings_next() {
    let mut text = OsString::new();
    text.extend(NextPanics(vec![OsString::from("a")]));
}

pub fn panic_case_os_string_extend_strs_next() {
    let mut text = OsString::new();
    text.extend(NextPanics(vec![OsStr::new("a")]));
}

pub fn panic_case_os_string_extend_cows_next() {
    let mut text = OsString::new();
    text.extend(NextPanics(vec![Cow::Borrowed(OsStr::new("a"))]));
}

pub fn panic_case_os_string_collect_strings_next() {
    let _text = NextPanics(vec![OsString::from("a")]).collect::<OsString>();
}

pub fn panic_case_os_string_collect_strs_next() {
    let _text = NextPanics(vec![OsStr::new("a")]).collect::<OsString>();
}

pub fn panic_case_os_string_collect_cows_next() {
    let _text = NextPanics(vec![Cow::Borrowed(OsStr::new("a"))]).collect::<OsString>();
}

pub fn panic_case_debug_list_entries_next() {
    let _text = format!("{:?}", Entries::List);
}

pub fn panic_case_debug_set_entries_next() {
    let _text = format!("{:?}", Entries::Set);
}

pub fn panic_case_debug_map_entries_next() {
    let _text = format!("{:?}", Entries::Map);
}
