//! Covers: fixtures::narrowed_payloads.
//! What toml's deserializers do with options of enums: a match that copies a payload of `Copy`
//! fields out of a variant, a field of which is itself an option; and a function generic over what
//! it drops whose last expression panics in one branch, or calls a function that never returns;
//! and a closure that narrows a copied payload out of each item.

#[derive(Clone, Copy, Debug)]
struct Date {
    year: u16,
    month: u8,
}

#[derive(Clone, Copy, Debug)]
struct Datetime {
    date: Option<Date>,
    offset: Option<i8>,
}

#[derive(Debug)]
enum VisitMap {
    Datetime(Datetime),
    Key(String),
}

fn next_key(step: u8) -> Option<VisitMap> {
    match step {
        0 => Some(VisitMap::Datetime(Datetime {
            date: Some(Date {
                year: 1979,
                month: 5,
            }),
            offset: None,
        })),
        1 => Some(VisitMap::Key("title".to_string())),
        _ => None,
    }
}

fn visited(step: u8) -> String {
    match next_key(step) {
        Some(VisitMap::Datetime(datetime)) => match datetime.date {
            Some(date) => format!("{}-{:02} {:?}", date.year, date.month, datetime.offset),
            None => "no date".to_string(),
        },
        Some(VisitMap::Key(key)) => format!("key {key}"),
        None => "end".to_string(),
    }
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Takes what it is handed, which it drops, and panics where nothing is left to take.
fn next_value<S: FnOnce(Date) -> String>(
    slot: &mut Option<Date>,
    seed: S,
    _guard: Noisy,
) -> String {
    if let Some(date) = slot.take() {
        seed(date)
    } else {
        panic!("next_value called before next_key")
    }
}

fn stop(reason: &str) -> ! {
    panic!("stopped: {reason}")
}

fn first_year(values: &[Option<Datetime>], _guard: Noisy) -> u16 {
    match values.first() {
        Some(Some(Datetime {
            date: Some(date), ..
        })) => date.year,
        Some(_) => 0,
        None => stop("no values"),
    }
}

fn years(values: &[Datetime]) -> Vec<u16> {
    values
        .iter()
        .copied()
        .filter_map(|datetime| datetime.date.map(|date| date.year))
        .collect()
}

pub fn main() {
    for step in 0..3 {
        println!("{}", visited(step));
    }
    let mut slot = Some(Date {
        year: 2001,
        month: 9,
    });
    let named = next_value(
        &mut slot,
        |date| format!("{}/{}", date.year, date.month),
        Noisy("guard"),
    );
    println!("{named} {slot:?}");
    let datetimes = [
        Datetime {
            date: Some(Date {
                year: 1990,
                month: 1,
            }),
            offset: Some(2),
        },
        Datetime {
            date: None,
            offset: None,
        },
        Datetime {
            date: Some(Date {
                year: 2020,
                month: 12,
            }),
            offset: None,
        },
    ];
    println!("{:?}", years(&datetimes));
    let options = [Some(datetimes[0]), None];
    println!("{}", first_year(&options, Noisy("year guard")));
}

pub fn panic_case_never_returns() {
    let _year = first_year(&[], Noisy("stopped guard"));
}

pub fn panic_case_next_value_before_key() {
    let mut slot = None;
    let _never = next_value(
        &mut slot,
        |date| format!("{date:?}"),
        Noisy("unwound guard"),
    );
}
