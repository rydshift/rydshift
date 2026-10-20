//! What a crate reaches of its dependencies in the forms crates publish it: items re-exported
//! under another crate's paths, a macro that names its crate's items through `$crate`, a value a
//! build script handed its crate, a derive that runs on the host, generic code that calls what
//! its crate keeps private, a crate from crates.io, and two versions of one crate; and values of
//! the dependencies through the traits they implement there: derived, operators, conversions,
//! iterators and trait objects.

use std::collections::BTreeSet;

use either::Either;
use fixtures_dependency::shapes::Shape;
use fixtures_dependency::{BaseCounter, Named, Tagged, boxed_named, describe_all};
use fixtures_dependency_base::values::{Countdown, Point};
use fixtures_dependency_base::{Describe, built, loud, total};

#[derive(fixtures_dependency_derive::Describe)]
struct Plain;

#[derive(fixtures_dependency_derive::Describe)]
enum Choice {
    Only,
}

fn sided(value: u8) -> Either<u8, String> {
    if value.is_multiple_of(2) {
        Either::Left(value)
    } else {
        Either::Right(format!("odd {value}"))
    }
}

pub fn main() {
    let mut counter = BaseCounter::new();
    println!("re-exported {}", counter.bump());
    println!("re-exported {:.1}", Shape::Square { side: 3.0 }.area());
    {
        let loud = loud!(7u8);
        println!("macro {}", loud.0);
    }
    println!("built {}", built());
    println!("derived {} / {}", Plain.describe(), Plain.shout());
    let Choice::Only = Choice::Only;
    println!("derived {}", Choice::Only.describe());
    println!("total {}", total(&[1u8, 2, 3]));
    println!("total {}", total(&[70_000u32, 1]));
    for value in [4, 5] {
        match sided(value) {
            Either::Left(even) => println!("left {even}"),
            Either::Right(odd) => println!("right {odd}"),
        }
    }
    println!("flipped {:?}", sided(6).flip().left());
    let later: either_two::Either<u8, ()> = either_two::Either::Left(1);
    println!("{}", later.side());
    println!("{}", either_two::Either::<(), u8>::Right(2).side());

    let moved = Point::from((1, 2)) + Point { x: 3, y: 4 };
    println!(
        "{moved:?} {} {:?}",
        moved == Point { x: 4, y: 6 },
        Point::default()
    );
    let mut points = vec![Point { x: 2, y: 0 }, Point { x: 1, y: 5 }, moved];
    points.sort();
    println!("{points:?} {:?}", points.iter().max());
    let unique: BTreeSet<Point> = points.iter().copied().chain([moved]).collect();
    println!("unique {}", unique.len());
    let converted: Point = (7, 8).into();
    println!("{converted:?}");
    println!("{:?}", Countdown(3).collect::<Vec<_>>());
    for value in Countdown(2) {
        println!("countdown {value}");
    }
    println!("{}", Countdown(4).map(u32::from).sum::<u32>());
    let described: Vec<Box<dyn Describe>> =
        vec![boxed_named("bo"), Box::new(Plain), Box::new(Tagged)];
    for item in &described {
        println!("{} / {}", item.describe(), item.shout());
    }
    println!(
        "{:?}",
        describe_all(&[Named {
            name: "cy".to_owned()
        }])
    );
}
