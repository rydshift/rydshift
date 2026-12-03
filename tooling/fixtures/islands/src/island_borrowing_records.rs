//! Structs and enums that borrow, lent to island functions: the export holds what each field
//! borrows for the call and builds the value over it, by value, inside an option and a tuple,
//! one inside another, by position, over two lifetimes, and of a variant with no fields; and
//! given back by them, each field written as what it borrows, of what was lent, of what lives
//! for the whole program, and in a vector; and a `Cow` given back, borrowed and owned.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// Rules over what they borrow, as a validator holds them.
#[derive(Debug, Clone, Copy)]
pub struct Rules<'rules> {
    pub names: &'rules [u16],
    pub message: Option<&'rules str>,
    pub limit: u8,
}

/// Borrowed text by position, beside a number.
#[derive(Debug, Clone, Copy)]
pub struct Labelled<'text>(pub &'text str, pub i32);

/// Two lifetimes, one per field.
#[derive(Debug)]
pub struct Pair<'left, 'right> {
    pub left: &'left str,
    pub right: &'right [String],
}

/// An enum that borrows in some variants and not others, one holding rules.
#[derive(Debug)]
pub enum Shape<'shape> {
    Empty,
    Named(&'shape str, Rules<'shape>),
    Sized {
        width: u32,
        label: Option<&'shape str>,
    },
}

fn checked(rules: Rules<'_>) -> String {
    set_aside!();
    let total: u32 = rules.names.iter().map(|name| u32::from(*name)).sum();
    let over = total > u32::from(rules.limit);
    format!("{total} over {}: {over} {:?}", rules.limit, rules.message)
}

fn maybe_checked(rules: Option<Rules<'_>>, extra: (Labelled<'_>, u8)) -> String {
    set_aside!();
    let (label, scale) = extra;
    let count = rules.map_or(0, |rules| rules.names.len());
    format!("{} {} {count} {scale}", label.0, label.1)
}

fn joined(pair: Pair<'_, '_>) -> String {
    set_aside!();
    format!("{}: {}", pair.left, pair.right.join("+"))
}

fn described(shape: Shape<'_>) -> String {
    set_aside!();
    match shape {
        Shape::Empty => String::from("empty"),
        Shape::Named(name, rules) => format!("{name} with {}", checked(rules)),
        Shape::Sized { width, label } => format!("{width} wide, {label:?}"),
    }
}

/// A finding that names what it found by text that lives for the whole program.
#[derive(Debug)]
pub struct Finding {
    pub field: String,
    pub kind: &'static str,
}

fn findings(fields: &[String]) -> Vec<Finding> {
    set_aside!();
    fields
        .iter()
        .map(|field| Finding {
            field: field.clone(),
            kind: if field.is_empty() { "empty" } else { "named" },
        })
        .collect()
}

/// Rules over what it was lent, given back borrowing it.
fn first_rules(names: &[u16]) -> Rules<'_> {
    set_aside!();
    Rules {
        names: names.get(..1).unwrap_or_default(),
        message: Some("first"),
        limit: 1,
    }
}

/// An enum that borrows, given back.
fn shaped(name: &str, width: u32) -> Shape<'_> {
    set_aside!();
    if width == 0 {
        Shape::Named(
            name,
            Rules {
                names: &[],
                message: None,
                limit: 0,
            },
        )
    } else {
        Shape::Sized {
            width,
            label: Some(name),
        }
    }
}

/// Text borrowed where it is already upper case, and owned where it had to be made so.
fn upper(text: &str) -> std::borrow::Cow<'_, str> {
    set_aside!();
    if text.chars().all(|letter| !letter.is_lowercase()) {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(text.to_uppercase())
    }
}

/// Bytes borrowed, or owned without their zeros.
fn unzeroed(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    set_aside!();
    if bytes.contains(&0) {
        std::borrow::Cow::Owned(bytes.iter().copied().filter(|byte| *byte != 0).collect())
    } else {
        std::borrow::Cow::Borrowed(bytes)
    }
}

pub fn main() {
    for text in ["LOUD", "quiet"] {
        let cow = upper(text);
        println!("{cow} {}", matches!(cow, std::borrow::Cow::Borrowed(_)));
    }
    for bytes in [&[1_u8, 2][..], &[0, 3, 0]] {
        let cow = unzeroed(bytes);
        println!("{cow:?} {}", matches!(cow, std::borrow::Cow::Owned(_)));
    }
    println!("{:?}", findings(&[String::from("a"), String::new()]));
    let held = [7_u16, 8];
    println!("{:?}", first_rules(&held));
    println!("{:?}", first_rules(&[]));
    println!("{:?} {:?}", shaped("wide", 3), shaped("narrow", 0));
    let names = vec![3, 4, 5];
    let message = String::from("too many");
    let rules = Rules {
        names: &names,
        message: Some(&message),
        limit: 10,
    };
    println!("{}", checked(rules));
    println!(
        "{}",
        checked(Rules {
            names: &[],
            message: None,
            limit: 0,
        })
    );
    println!("{}", maybe_checked(Some(rules), (Labelled("label", -2), 7)));
    println!("{}", maybe_checked(None, (Labelled("", 0), 0)));
    let words = vec![String::from("a"), String::from("bc")];
    println!(
        "{}",
        joined(Pair {
            left: "words",
            right: &words,
        })
    );
    println!("{}", described(Shape::Empty));
    println!("{}", described(Shape::Named("named", rules)));
    println!(
        "{}",
        described(Shape::Sized {
            width: 4,
            label: Some("wide"),
        })
    );
    // The value lent is the program's still, unchanged by the call.
    println!("{rules:?}");
}
