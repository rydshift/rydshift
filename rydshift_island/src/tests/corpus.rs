//! The island's half of the byte codec, against the corpus both halves share.

use std::collections::{BinaryHeap, LinkedList};
use std::ffi::OsString;
use std::fmt::Debug;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::ops::Bound;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::process::ExitCode;
use std::task::Poll;
use std::time::Duration;
use std::{borrow::Cow, borrow::ToOwned};
use std::{boxed::Box, string::String, vec, vec::Vec};

use super::wire::{decoded, encoded};
use crate::wire::{Decode, Encode};

const CORPUS: &str = include_str!("../../corpus.txt");

/// The lines of the corpus as a name, a type and bytes in hexadecimal.
fn lines() -> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    CORPUS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split(' ');
            Some((
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            ))
        })
}

fn unhex(hex: &str) -> Option<Vec<u8>> {
    if hex == "-" {
        return Some(Vec::new());
    }
    (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok())
        .collect()
}

/// Checks the corpus line `name` against `value`, both ways, and notes that it was checked.
fn crosses<Value: Encode + Decode + PartialEq + Debug>(
    checked: &mut Vec<&'static str>,
    name: &'static str,
    ty: &str,
    value: Value,
) {
    let line = lines().find(|(found, found_ty, _, _)| *found == name && *found_ty == ty);
    assert!(line.is_some(), "the corpus has no `{name}` of type `{ty}`");
    let (_, _, into_hex, from_hex) = line.unwrap_or(("", "", "", ""));
    let into = unhex(into_hex).unwrap_or_default();
    let from = unhex(from_hex).unwrap_or_default();
    assert_eq!(encoded(&value), Ok(from.clone()), "`{name}` as bytes");
    // The bytes of what was read say more than its equality does: a zero keeps its sign.
    assert_eq!(
        decoded::<Value>(&into).map(|read| encoded(&read)),
        Ok(Ok(from.clone())),
        "`{name}` read and written again"
    );
    assert_eq!(decoded::<Value>(&into), Ok(value), "`{name}` from bytes");
    checked.push(name);
}

/// Checks the corpus line `name` against `value`, which only comes from the island.
fn given_back<Value: Encode>(
    checked: &mut Vec<&'static str>,
    name: &'static str,
    ty: &str,
    value: Value,
) {
    let line = lines().find(|(found, found_ty, _, _)| *found == name && *found_ty == ty);
    assert!(line.is_some(), "the corpus has no `{name}` of type `{ty}`");
    let (_, _, _, from_hex) = line.unwrap_or(("", "", "", ""));
    assert_eq!(
        encoded(&value),
        Ok(unhex(from_hex).unwrap_or_default()),
        "`{name}` as bytes"
    );
    checked.push(name);
}

#[test]
fn every_line_of_the_corpus_is_the_value_it_is_here() {
    let mut checked = Vec::new();
    let seen = &mut checked;
    crosses(seen, "byte", "u8", 255_u8);
    crosses(seen, "negative", "i32", -2_i32);
    crosses(seen, "short", "i16", i16::MIN);
    crosses(seen, "wide", "u64", 1_u64 << 63);
    crosses(seen, "signed_wide", "i64", i64::MIN);
    crosses(seen, "widest", "u128", u128::MAX - 1);
    crosses(seen, "lowest", "i128", i128::MIN);
    crosses(seen, "single", "f32", 1.5_f32);
    crosses(seen, "negative_zero", "f64", -0.0_f64);
    crosses(seen, "smallest", "f64", 5e-324_f64);
    crosses(seen, "truth", "bool", true);
    crosses(seen, "falsehood", "bool", false);
    crosses(seen, "letter", "char", '\u{1F600}');
    crosses(seen, "null_letter", "char", '\0');
    crosses(seen, "text", "text", "h\u{e9}llo \u{1F600}".to_owned());
    crosses(seen, "empty_text", "text", String::new());
    crosses(seen, "bytes", "vec_u8", vec![1_u8, 2, 3]);
    crosses(seen, "no_bytes", "vec_u8", Vec::<u8>::new());
    crosses(
        seen,
        "nested",
        "vec_vec_u16",
        vec![vec![1_u16], vec![], vec![2, 3]],
    );
    crosses(seen, "pair", "tuple_i8_text", (-1_i8, "a".to_owned()));
    crosses(seen, "triple", "array_u16_3", [1_u16, 2, 3]);
    crosses(seen, "some", "option_u32", Some(7_u32));
    crosses(seen, "none", "option_u32", None::<u32>);
    crosses(seen, "some_none", "option_option_bool", Some(None::<bool>));
    crosses(seen, "some_some", "option_option_bool", Some(Some(true)));
    crosses(seen, "ok", "result_u8_text", Ok::<u8, String>(9));
    crosses(
        seen,
        "err",
        "result_u8_text",
        Err::<u8, String>("no".to_owned()),
    );
    crosses(seen, "unit", "unit", ());
    crosses(
        seen,
        "marker",
        "phantom_data",
        std::marker::PhantomData::<String>,
    );
    crosses(
        seen,
        "texts",
        "vec_text",
        vec![String::new(), "\u{20AC}".to_owned()],
    );
    crosses(
        seen,
        "path",
        "pathbuf",
        PathBuf::from(OsString::from_vec(vec![b'a', b'/', b'b'])),
    );
    crosses(
        seen,
        "unspoken_path",
        "pathbuf",
        PathBuf::from(OsString::from_vec(vec![0xFF, b'/'])),
    );
    given_back(seen, "borrowed_cow", "cow_text", Cow::Borrowed("ab"));
    given_back(
        seen,
        "owned_cow",
        "cow_text",
        Cow::<str>::Owned("ab".to_owned()),
    );
    crosses(seen, "boxed_text", "box_text", Box::<str>::from("ab"));
    crosses(
        seen,
        "boxed_slice",
        "box_slice_u16",
        Box::<[u16]>::from([1, 2]),
    );
    crosses(seen, "range", "range_u32", 3_u32..7);
    crosses(seen, "less", "ordering", std::cmp::Ordering::Less);
    crosses(seen, "greater", "ordering", std::cmp::Ordering::Greater);
    crosses(seen, "status", "exit_code", ExitCode::from(42));
    crosses(seen, "failure", "exit_code", ExitCode::FAILURE);
    crosses(seen, "pause", "duration", Duration::from_millis(3250));
    let short = Ipv4Addr::new(10, 0, 0, 1);
    let long = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1);
    crosses(seen, "address", "ip_addr", IpAddr::V4(short));
    crosses(seen, "long_address", "ip_addr", IpAddr::V6(long));
    crosses(
        seen,
        "socket",
        "socket_addr",
        SocketAddr::V4(SocketAddrV4::new(short, 8080)),
    );
    crosses(
        seen,
        "long_socket",
        "socket_addr",
        SocketAddr::V6(SocketAddrV6::new(long, 443, 7, 2)),
    );
    crosses(seen, "reversed", "reverse_u8", std::cmp::Reverse(7_u8));
    crosses(seen, "excluded", "bound_u8", Bound::Excluded(5_u8));
    crosses(seen, "unbounded", "bound_u8", Bound::<u8>::Unbounded);
    crosses(seen, "ready", "poll_u8", Poll::Ready(3_u8));
    crosses(seen, "pending", "poll_u8", Poll::<u8>::Pending);
    crosses(seen, "from", "range_from_u8", 4_u8..);
    let list = LinkedList::from([1_u8, 2]);
    crosses(seen, "list", "linked_list_u8", list);
    let mut heap = BinaryHeap::with_capacity(4);
    heap.extend([1_u8, 3]);
    assert_eq!(
        decoded::<BinaryHeap<u8>>(&encoded(&heap).unwrap_or_default()).map(BinaryHeap::into_vec),
        Ok(heap.clone().into_vec())
    );
    given_back(seen, "heap", "binary_heap_u8", heap);
    crosses(
        seen,
        "wide_tuple",
        "tuple_u8_8",
        (1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8),
    );
    // The standard library this crate's own tests are built with hands over no tree's nodes.
    let laid_out = ["tree", "empty_tree", "set"];
    let mut named: Vec<&str> = lines()
        .map(|(name, _, _, _)| name)
        .filter(|name| !laid_out.contains(name))
        .collect();
    named.sort_unstable();
    checked.sort_unstable();
    assert_eq!(checked, named, "a line of the corpus is checked by no half");
}
