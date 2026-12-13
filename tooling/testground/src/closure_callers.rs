//! Covers: fixtures::mapped_closure_sites, fixtures::relayed_closures.
//! The line of the standard library a `#[track_caller]` closure reports, where an iterator's `map`
//! calls it from each of its methods, and where generic code hands it on to the library.

mod mapped {
    use std::panic::Location;

    fn twice<Call: FnMut(u8) -> u32 + Clone>(values: &[u8], call: Call) {
        let mapped = values.iter().copied().map(call);
        println!("{}", mapped.clone().count());
        println!("{:?}", mapped.rev().collect::<Vec<_>>());
    }
    #[track_caller]
    fn item(value: u8) -> u32 {
        println!("item {value} {}", Location::caller());
        1
    }

    struct Dropped(u8);
    impl Clone for Dropped {
        fn clone(&self) -> Dropped {
            println!("clone {}", self.0);
            Dropped(self.0 + 1)
        }
    }
    impl Drop for Dropped {
        fn drop(&mut self) {
            println!("drop {}", self.0);
        }
    }

    #[expect(
        clippy::unnecessary_fold,
        reason = "`fold` is what steps the mapped iterator"
    )]
    #[expect(clippy::map_clone, reason = "a map under another is what is zipped")]
    #[expect(
        clippy::manual_inspect,
        reason = "`map` is what calls the tracked closure"
    )]
    #[expect(
        clippy::double_ended_iterator_last,
        reason = "`last` is what calls the closure for each item"
    )]
    pub fn main() {
        let tracked = #[track_caller]
        |value: u8| {
            println!("{value} {}", Location::caller());
            value as u32
        };
        let values = [1_u8, 2, 3];
        println!("next {:?}", values.into_iter().map(tracked).next());
        println!("back {:?}", values.into_iter().map(tracked).next_back());
        println!(
            "fold {}",
            values
                .into_iter()
                .map(tracked)
                .fold(0, |sum, value| sum + value)
        );
        println!(
            "rfold {}",
            values
                .into_iter()
                .map(tracked)
                .rfold(0, |sum, value| sum + value)
        );
        println!(
            "try {:?}",
            values
                .into_iter()
                .map(tracked)
                .try_fold(0_u32, |sum, value| sum.checked_add(value))
        );
        println!(
            "rtry {:?}",
            values
                .into_iter()
                .map(tracked)
                .try_rfold(0_u32, |sum, value| sum.checked_add(value))
        );
        println!(
            "zip {:?}",
            values
                .iter()
                .map(|value| *value)
                .map(tracked)
                .zip(values.iter())
                .next()
        );
        println!(
            "vec {:?}",
            values.into_iter().map(tracked).collect::<Vec<_>>()
        );
        println!("item {}", values.into_iter().map(item).sum::<u32>());
        println!("item {:?}", values.into_iter().map(item).next());
        let owned = String::from("held");
        let holding = #[track_caller]
        move |value: u8| {
            println!("{owned} {value} {}", Location::caller());
            value as u32
        };
        let kept = values.into_iter().map(holding.clone());
        println!("{:?}", kept.clone().max());
        println!("{:?}", kept.last());
        twice(&values, tracked);
        twice(&values, holding);
        twice(&values, item);
        let mut total = 0;
        println!(
            "{:?}",
            values
                .into_iter()
                .map(
                    #[track_caller]
                    |value| {
                        total += value;
                        println!("{total} {}", Location::caller());
                        value
                    }
                )
                .min()
        );
        for value in values.into_iter().map(tracked) {
            println!("loop {value}");
        }
        let chained: u32 = values
            .into_iter()
            .map(tracked)
            .filter(|value| *value > 1)
            .map(
                #[track_caller]
                |value| {
                    println!("chained {}", Location::caller());
                    value
                },
            )
            .sum();
        println!("{chained}");
        let dropped = Dropped(1);
        let mut count = 0;
        let dropping = #[track_caller]
        move |value: u8| {
            count += value;
            println!("{} {count} {}", dropped.0, Location::caller());
            count
        };
        let mut first = values.into_iter().map(dropping);
        println!("{:?}", first.next());
        let second = first.clone();
        println!("{:?}", first.next());
        println!("{:?}", second.collect::<Vec<_>>());
        drop(first);
        println!("{:?}", values.iter().cloned().zip(values.iter()).last());
    }
}

mod relayed {
    use std::panic::Location;

    #[expect(
        clippy::unnecessary_map_on_constructor,
        reason = "`map` is what calls the callable handed on"
    )]
    fn mapped<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
        Some(1).map(call)
    }
    fn outer<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
        mapped(call)
    }
    fn either<Call: Fn(u8) -> u32 + Clone>(call: Call) -> u32 {
        call(1) + Some(2).map(call.clone()).unwrap_or(0) + Some(3).map(&call).unwrap_or(0)
    }
    #[track_caller]
    #[expect(
        clippy::unnecessary_literal_unwrap,
        reason = "`unwrap_or_else` is what calls the callable handed on"
    )]
    fn here<Call: FnOnce() -> u32>(call: Call) -> u32 {
        None.unwrap_or_else(call)
    }

    struct Runner<Call> {
        call: Call,
    }
    impl<Call: FnMut(u8) -> u32> Runner<Call> {
        fn run(&mut self) -> Option<u32> {
            Some(4).map(&mut self.call)
        }
    }
    trait Apply {
        fn apply(self) -> u32;
    }
    impl<Call: FnOnce() -> u32> Apply for Call {
        #[expect(
            clippy::unnecessary_literal_unwrap,
            reason = "`unwrap_or_else` is what calls the callable handed on"
        )]
        fn apply(self) -> u32 {
            None.unwrap_or_else(self)
        }
    }

    fn opaque() -> impl Fn(u8) -> u32 {
        #[track_caller]
        |value: u8| {
            println!("opaque {value} {}", Location::caller());
            5
        }
    }
    fn within<Call: Fn(u8) -> u32>(call: Call) -> u32 {
        let held = move || Some(6).map(&call).unwrap_or(0);
        held() + held()
    }
    fn lines<Call: FnMut(&u8) -> u32>(values: &[u8], call: Call) -> u32 {
        values.iter().map(call).sum()
    }

    fn kept<Call: Fn(&&u8) -> bool>(values: &[u8], call: &Call) -> Vec<u8> {
        values.iter().filter(call).copied().collect()
    }
    fn shown() -> impl Fn(&u8) -> u32 {
        #[track_caller]
        |value: &u8| {
            println!("shown {}", Location::caller());
            *value as u32
        }
    }

    pub fn main() {
        let tracked = #[track_caller]
        |value: u8| {
            println!("{value} {}", Location::caller());
            value as u32
        };
        println!("{:?}", mapped(tracked));
        println!("{:?}", outer(tracked));
        println!("{}", either(tracked));
        let none = #[track_caller]
        || {
            println!("none {}", Location::caller());
            9
        };
        println!("{}", here(none));
        println!("{}", none.apply());
        let mut total = 0;
        let mut runner = Runner {
            call: #[track_caller]
            |value: u8| {
                total += value as u32;
                println!("{}", Location::caller());
                total
            },
        };
        println!("{:?} {:?}", runner.run(), runner.run());
        println!("{:?}", Some(5).map(opaque()));
        println!("{:?}", mapped(opaque()));
        println!("{}", within(tracked));
        println!("{:?}", mapped(|value| value as u32 + 1));
        println!(
            "{}",
            lines(
                &[1, 2],
                #[track_caller]
                |value: &u8| {
                    println!("{}", Location::caller());
                    *value as u32
                }
            )
        );
        let seen = #[track_caller]
        |value: &u8| {
            println!("seen {}", Location::caller());
            *value as u32
        };
        println!("{}", [3].iter().map(&seen).sum::<u32>());
        println!("{}", lines(&[4], &seen));
        let big = #[track_caller]
        |value: &&u8| {
            println!("big {}", Location::caller());
            **value > 1
        };
        println!("{}", [1, 2].iter().filter(&big).count());
        println!("{:?}", kept(&[1, 2, 3], &big));
        println!("{}", [7].iter().map(shown()).sum::<u32>());
        println!("{}", lines(&[8], shown()));
    }
}

pub fn main() {
    mapped::main();
    relayed::main();
}
