//! Covers: fixtures::iterator_defaults.
//!
//! `Default` of the standard library's iterators through a bound: each gives nothing, an adapter
//! made of the defaults of what it adapts, a fuse keeping a `FusedIterator` once it ends, each
//! written by its `Debug` as Rust's is; and the default of a boxed `OsStr`.

use std::collections::{
    binary_heap, btree_map, btree_set, hash_map, hash_set, linked_list, vec_deque,
};
use std::ffi::OsStr;
use std::fmt::Debug;
use std::iter::{Chain, Cloned, Copied, Empty, Enumerate, Flatten, Fuse, RepeatN, Rev};

fn made<T: Default>() -> T {
    T::default()
}

/// What a default iterator hints it holds, gives first, and is left as.
fn stepped<I: Iterator + Default + Debug>(name: &str)
where
    I::Item: Debug,
{
    let mut iterator: I = made();
    let hint = iterator.size_hint();
    let first = iterator.next();
    println!("{name}: {hint:?} {first:?} {iterator:?}");
}

/// What a default iterator gives, counted.
fn counted<I: Iterator + Default>(name: &str) {
    println!("{name}: {}", made::<I>().count());
}

type Owned = std::vec::IntoIter<u8>;
type Lent = std::slice::Iter<'static, u8>;

pub fn main() {
    stepped::<Chain<Owned, Owned>>("chain");
    stepped::<Rev<Owned>>("rev");
    stepped::<Fuse<Owned>>("fuse");
    stepped::<Fuse<Chain<Owned, Empty<u8>>>>("fuse of a chain");
    stepped::<Enumerate<Lent>>("enumerate");
    stepped::<Copied<Lent>>("copied");
    stepped::<Cloned<std::slice::Iter<'static, String>>>("cloned");
    stepped::<Flatten<std::vec::IntoIter<Vec<u8>>>>("flatten");
    stepped::<Flatten<std::vec::IntoIter<Option<u8>>>>("flatten of options");
    stepped::<RepeatN<String>>("repeat_n");
    stepped::<std::array::IntoIter<u8, 2>>("array");
    stepped::<vec_deque::Iter<'static, u8>>("deque");
    stepped::<vec_deque::IterMut<'static, u8>>("deque mut");
    stepped::<linked_list::Iter<'static, u8>>("list");
    stepped::<linked_list::IntoIter<u8>>("list into");
    stepped::<binary_heap::Iter<'static, u8>>("heap");
    stepped::<binary_heap::IntoIter<u8>>("heap into");
    stepped::<btree_map::Iter<'static, u8, char>>("tree");
    stepped::<btree_map::Range<'static, u8, char>>("tree range");
    stepped::<btree_map::IntoIter<u8, char>>("tree into");
    stepped::<btree_map::Keys<'static, u8, char>>("tree keys");
    stepped::<btree_map::Values<'static, u8, char>>("tree values");
    stepped::<btree_map::IntoKeys<u8, char>>("tree into keys");
    stepped::<btree_map::IntoValues<u8, char>>("tree into values");
    stepped::<btree_set::Iter<'static, u8>>("tree set");
    stepped::<btree_set::Range<'static, u8>>("tree set range");
    stepped::<btree_set::IntoIter<u8>>("tree set into");
    counted::<btree_map::IterMut<'static, u8, char>>("tree mut");
    counted::<btree_map::ValuesMut<'static, u8, char>>("tree values mut");
    counted::<btree_map::RangeMut<'static, u8, char>>("tree range mut");
    counted::<hash_map::Iter<'static, u8, char>>("hash");
    counted::<hash_map::IterMut<'static, u8, char>>("hash mut");
    counted::<hash_map::IntoIter<u8, char>>("hash into");
    counted::<hash_map::Keys<'static, u8, char>>("hash keys");
    counted::<hash_map::Values<'static, u8, char>>("hash values");
    counted::<hash_map::ValuesMut<'static, u8, char>>("hash values mut");
    counted::<hash_map::IntoKeys<u8, char>>("hash into keys");
    counted::<hash_map::IntoValues<u8, char>>("hash into values");
    counted::<hash_set::Iter<'static, u8>>("hash set");
    counted::<hash_set::IntoIter<u8>>("hash set into");
    counted::<linked_list::IterMut<'static, u8>>("list mut");
    let text: Box<OsStr> = made();
    println!("{text:?} {}", text.is_empty());
}
