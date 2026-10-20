//! `Option` methods on a payload that is a type parameter, a reference to one, or another option.

fn unwrap_it<T>(value: Option<T>) -> T {
    value.unwrap()
}

fn expect_it<T>(value: Option<T>) -> T {
    value.expect("a value")
}

fn or_fallback<T>(value: Option<T>, fallback: T) -> T {
    value.unwrap_or(fallback)
}

fn or_computed<T: Clone>(value: Option<T>, fallback: &T) -> T {
    value.unwrap_or_else(|| fallback.clone())
}

fn or_default<T: Default>(value: Option<T>) -> T {
    value.unwrap_or_default()
}

fn twice<T: Clone>(value: Option<&T>) -> Option<(T, T)> {
    value.map(|inner| (inner.clone(), inner.clone()))
}

fn first_copied<T: Copy>(values: &[T]) -> Option<T> {
    let first = *values.first()?;
    Some(first)
}

fn is_wanted<T: PartialEq>(value: Option<&T>, wanted: &T) -> bool {
    value.is_some_and(|inner| inner == wanted)
}

fn is_absent_or<T: PartialEq>(value: Option<&T>, wanted: &T) -> bool {
    value.is_none_or(|inner| inner == wanted)
}

fn first_if_last<T: Clone + PartialEq>(values: &[T]) -> Option<T> {
    values.first().and_then(|first| {
        values
            .last()
            .filter(|last| *last == first)
            .map(|_| first.clone())
    })
}

fn by_match<T>(value: Option<T>, fallback: T) -> T {
    match value {
        Some(inner) => inner,
        None => fallback,
    }
}

fn inner_is_none<T>(value: Option<Option<T>>) -> bool {
    value.is_some_and(|inner| inner.is_none())
}

fn flat<T>(value: Option<Option<T>>) -> Option<T> {
    value.flatten()
}

fn paired<Left, Right>(left: Option<Left>, right: Option<Right>) -> Option<(Left, Right)> {
    left.zip(right)
}

fn or_error<T>(value: Option<T>, message: &str) -> Result<T, String> {
    value.ok_or(message.to_string())
}

fn length_or<T>(value: Option<Vec<T>>, fallback: usize) -> usize {
    value.map_or(fallback, |items| items.len())
}

fn cloned_out<T: Clone>(value: Option<&T>) -> Option<T> {
    value.cloned()
}

fn count<T>(value: Option<T>) -> usize {
    value.iter().count()
}

/// Locals that start as a literal: TypeScript narrows each to the literal's type until the
/// next assignment.
fn concrete() {
    let mut nested: Option<Option<i32>> = Some(None);
    println!("{:?} {:?}", nested.unwrap(), nested.unwrap_or(Some(1)));
    nested = Some(Some(3));
    println!("{:?} {}", nested.flatten(), nested.unwrap().unwrap_or(0));
    nested = None;
    println!("{:?} {:?}", nested.flatten(), nested.unwrap_or(Some(2)));

    let mut unit: Option<()> = Some(());
    println!("{:?} {:?}", unit.unwrap(), unit.map(|()| 1));
    unit = None;
    println!("{:?}", unit.map(|()| 1));

    let mut absent: Option<i32> = None;
    let mut word: Option<&str> = None;
    println!(
        "{} {:?} {:?} {:?}",
        absent.unwrap_or(5),
        absent.map(|value| value + 1),
        absent.zip(Some("x")),
        Some(1).zip(word)
    );
    println!(
        "{:?} {:?} {} {}",
        absent.or(Some(2)),
        absent.ok_or("absent"),
        absent.iter().count(),
        word.unwrap_or_default().len()
    );
    absent = Some(7);
    word = Some("held");
    println!(
        "{} {:?} {:?} {}",
        absent.unwrap_or(5),
        absent.zip(word),
        absent.ok_or("absent"),
        word.unwrap_or_default().len()
    );
}

pub fn main() {
    concrete();
    println!("{:?} {:?}", first_copied(&[7, 8]), first_copied::<f64>(&[]));
    println!("{} {}", unwrap_it(Some(3)), expect_it(Some("text")));
    println!("{} {}", or_fallback(None, 4), or_fallback(Some(5), 4));
    println!(
        "{} {}",
        or_computed(None, &String::from("made")),
        or_computed(Some(String::from("held")), &String::from("made"))
    );
    println!("{} {:?}", or_default::<i32>(None), or_default(Some("set")));
    println!(
        "{:?} {:?} {:?}",
        or_default::<&str>(None),
        or_default::<&[i32]>(None),
        or_default::<Vec<String>>(None)
    );
    println!(
        "{:?} {:?}",
        twice(Some(&String::from("a"))),
        twice::<i32>(None)
    );
    println!(
        "{} {} {}",
        is_wanted(Some(&5), &5),
        is_wanted(Some(&5), &6),
        is_wanted(None, &6)
    );
    println!("{} {}", is_absent_or(Some(&5), &6), is_absent_or(None, &6));
    println!(
        "{:?} {:?} {:?}",
        first_if_last(&[1, 2, 1]),
        first_if_last(&[1, 2, 3]),
        first_if_last::<i32>(&[])
    );
    println!("{} {}", by_match(Some("x"), "y"), by_match(None, "y"));
    println!(
        "{} {} {}",
        inner_is_none(Some(None::<i32>)),
        inner_is_none(Some(Some(1))),
        inner_is_none(None::<Option<i32>>)
    );
    println!(
        "{:?} {:?} {:?}",
        flat(Some(Some(7))),
        flat(Some(None::<i32>)),
        flat(Some(Some(None::<i32>)))
    );
    println!("{:?}", unwrap_it(Some(None::<i32>)));
    println!(
        "{:?} {:?}",
        unwrap_it(Some(Some(()))),
        or_fallback(None, ())
    );
    println!(
        "{:?} {:?}",
        paired(Some(1), Some(None::<bool>)),
        paired(Some(1), None::<bool>)
    );
    println!(
        "{:?} {:?}",
        or_error(Some(2), "absent"),
        or_error(None::<i32>, "absent")
    );
    println!(
        "{} {}",
        length_or(Some(vec![1, 2, 3]), 9),
        length_or(None::<Vec<i32>>, 9)
    );
    println!(
        "{:?} {:?}",
        cloned_out(Some(&vec![1, 2])),
        cloned_out(Some(&None::<i32>))
    );
    println!("{} {}", count(Some(None::<i32>)), count(None::<i32>));
}

pub fn panic_case_unwrap_none_of_a_parameter() {
    let absent: Option<Option<i32>> = None;
    println!("{:?}", unwrap_it(absent));
}

pub fn panic_case_expect_none_of_a_parameter() {
    println!("{}", expect_it(None::<&str>));
}
