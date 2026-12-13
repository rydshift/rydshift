//! A `#[track_caller]` closure the standard library calls reports the line of the library that
//! calls it, and a function, or a conversion an impl tracks, the line of the `Fn` trait's method.

use std::panic::Location;

struct Named(u8);
impl From<u8> for Named {
    #[track_caller]
    fn from(value: u8) -> Named {
        println!("from at {}", Location::caller());
        Named(value)
    }
}

#[track_caller]
fn plain(value: u8) -> u8 {
    println!("plain at {}", Location::caller());
    value
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "`unwrap_or_else` is what calls the closure"
)]
#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "`map` is what calls the callable"
)]
pub fn main() {
    let tracked = #[track_caller]
    |value: u8| {
        println!("{value} at {}", Location::caller());
        value
    };
    println!("{:?}", Some(1).map(tracked));
    println!("{:?}", Some(2).map(plain));
    println!("{:?}", Some(3).map(Named::from).map(|named| named.0));
    let held: Option<Named> = Some(4).map(Into::into);
    println!("{:?}", held.map(|named| named.0));
    println!(
        "{}",
        None.unwrap_or_else(
            #[track_caller]
            || {
                println!("else {}", Location::caller());
                5
            }
        )
    );
    println!(
        "{}",
        [6_u8, 7].into_iter().fold(
            0,
            #[track_caller]
            |sum, value| {
                println!("fold {}", Location::caller());
                sum + value
            }
        )
    );
    let mut kept = vec![8_u8, 9];
    kept.retain(
        #[track_caller]
        |value| {
            println!("retain {}", Location::caller());
            *value > 8
        },
    );
    println!("{kept:?}");
    println!(
        "{:?}",
        Some(1_u8).filter(
            #[track_caller]
            |value| {
                println!("filter {}", Location::caller());
                *value > 8
            }
        )
    );
}
