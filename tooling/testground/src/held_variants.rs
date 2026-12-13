//! Enums matched through places that are no local's: an element of a slice, a payload of an option
//! in a tuple, an option of an option and a result, with the fields of the variant borrowed to be
//! changed, copied, moved and matched further.

use std::borrow::Cow;
use std::ops::ControlFlow;

#[derive(Debug, Clone, PartialEq)]
enum Part {
    Literal(String),
    Count(u32),
    Pair { left: Option<u32>, right: String },
    Nested(Box<Part>),
    Empty,
}

fn merge(parts: Vec<Part>) -> Vec<Part> {
    let mut merged: Vec<Part> = Vec::new();
    for part in parts {
        match (merged.last_mut(), part) {
            (Some(Part::Literal(previous)), Part::Literal(next)) => previous.push_str(&next),
            (Some(Part::Count(count)), Part::Count(more)) if more > 1 => *count += more,
            (
                Some(Part::Pair {
                    left: Some(left),
                    right,
                }),
                Part::Count(more),
            ) => {
                *left += more;
                right.push('+');
            }
            (Some(Part::Nested(inner)), Part::Empty) => {
                if let Part::Count(count) = &mut **inner {
                    *count *= 10;
                }
            }
            (_, part) => merged.push(part),
        }
    }
    merged
}

fn slices(parts: &mut [Part]) -> String {
    match parts {
        [Part::Literal(first), .., Part::Literal(last)] => {
            first.push_str(last);
            last.clear();
            format!("both {first}")
        }
        [Part::Count(count), rest @ ..] => {
            *count += 1;
            format!("{count} and {}", rest.len())
        }
        [
            ..,
            Part::Pair {
                left: Some(left), ..
            },
        ] => {
            *left += 5;
            format!("left {left}")
        }
        [] => "none".to_owned(),
        _ => "other".to_owned(),
    }
}

fn read_slice(parts: &[Part]) -> u32 {
    match parts {
        [Part::Count(first), Part::Count(second)] => first + second,
        [
            Part::Pair {
                left: Some(left),
                right,
            },
        ] if !right.is_empty() => *left,
        [Part::Nested(inner), ..] => match &**inner {
            Part::Count(count) => *count,
            _ => 1,
        },
        _ => 0,
    }
}

fn doubled(held: &mut Option<Option<Part>>) -> u32 {
    match held {
        Some(Some(Part::Count(count))) => {
            *count += 1;
            *count
        }
        Some(Some(Part::Literal(text))) => {
            text.push('?');
            2
        }
        Some(Some(Part::Pair {
            left: left @ Some(_),
            ..
        })) => left.take().unwrap_or(0),
        Some(Some(_)) => 3,
        Some(None) => 4,
        None => 5,
    }
}

fn outcomes(pair: &mut (Result<Part, String>, Option<Result<u32, Part>>)) -> String {
    match pair {
        (Ok(Part::Literal(text)), Some(Ok(count))) => {
            *count += 1;
            text.push_str("ok");
            format!("{text} {count}")
        }
        (Err(error), Some(Err(Part::Literal(text)))) => {
            error.push_str(text);
            text.clear();
            error.clone()
        }
        (Ok(part), None) => {
            *part = Part::Empty;
            "emptied".to_owned()
        }
        (_, Some(Err(_) | Ok(_))) => "rest".to_owned(),
        (Err(error), None) => error.clone(),
    }
}

#[expect(clippy::type_complexity, reason = "enums held in enums and a tuple")]
fn tagged(
    pair: (
        Option<Cow<'_, str>>,
        Option<Option<ControlFlow<u32, String>>>,
    ),
) -> String {
    match pair {
        (Some(Cow::Borrowed(text)), Some(Some(ControlFlow::Continue(more)))) => {
            format!("{text}{more}")
        }
        (Some(Cow::Owned(text)), Some(Some(ControlFlow::Break(code)))) => format!("{text} {code}"),
        (None, Some(Some(ControlFlow::Break(code)))) => code.to_string(),
        (text, _) => format!("{text:?}"),
    }
}

fn either(parts: (Option<Part>, Option<Part>)) -> u32 {
    match parts {
        (Some(Part::Count(count)), _) | (None, Some(Part::Count(count))) => count,
        (Some(Part::Literal(text) | Part::Pair { right: text, .. }), None) => {
            u32::try_from(text.len()).unwrap_or(0)
        }
        (first, second) => u32::from(first.is_some()) + u32::from(second.is_some()),
    }
}

pub fn main() {
    let text = |text: &str| Part::Literal(text.to_owned());
    let pair = |left| Part::Pair {
        left,
        right: "r".to_owned(),
    };
    println!(
        "{:?}",
        merge(vec![
            text("a"),
            text("b"),
            Part::Count(1),
            Part::Count(2),
            Part::Count(1)
        ])
    );
    println!(
        "{:?}",
        merge(vec![
            pair(Some(1)),
            Part::Count(4),
            pair(None),
            Part::Count(4)
        ])
    );
    println!(
        "{:?}",
        merge(vec![
            Part::Nested(Box::new(Part::Count(3))),
            Part::Empty,
            Part::Empty
        ])
    );
    for mut parts in [
        vec![text("a"), Part::Empty, text("b")],
        vec![Part::Count(1), Part::Empty],
        vec![Part::Empty, pair(Some(2))],
        vec![pair(None)],
        vec![],
    ] {
        println!("{} {:?}", slices(&mut parts), parts);
    }
    println!(
        "{} {} {} {}",
        read_slice(&[Part::Count(1), Part::Count(2)]),
        read_slice(&[pair(Some(9))]),
        read_slice(&[Part::Nested(Box::new(Part::Count(8))), Part::Empty]),
        read_slice(&[pair(None)])
    );
    for mut held in [
        Some(Some(Part::Count(1))),
        Some(Some(text("t"))),
        Some(Some(pair(Some(6)))),
        Some(Some(pair(None))),
        Some(None),
        None,
    ] {
        println!("{} {:?}", doubled(&mut held), held);
    }
    for mut held in [
        (Ok(text("x")), Some(Ok(1))),
        (Err("e".to_owned()), Some(Err(text("more")))),
        (Ok(Part::Count(1)), None),
        (Err("f".to_owned()), Some(Ok(1))),
        (Err("g".to_owned()), None),
    ] {
        println!("{} {:?}", outcomes(&mut held), held);
    }
    println!(
        "{}",
        tagged((
            Some(Cow::Borrowed("b")),
            Some(Some(ControlFlow::Continue("c".to_owned())))
        ))
    );
    println!(
        "{}",
        tagged((
            Some(Cow::Owned("o".to_owned())),
            Some(Some(ControlFlow::Break(3)))
        ))
    );
    println!(
        "{} {}",
        tagged((None, Some(Some(ControlFlow::Break(4))))),
        tagged((None, Some(None)))
    );
    println!(
        "{} {} {} {} {}",
        either((Some(Part::Count(3)), None)),
        either((None, Some(Part::Count(4)))),
        either((Some(text("abc")), None)),
        either((Some(pair(None)), None)),
        either((Some(Part::Empty), Some(Part::Empty)))
    );
}
