//! Names a program is free to choose that the generated code also has a use for: the runtime's
//! own names, the names the compiler makes up, and names bound elsewhere in the module.

mod helpers {
    pub fn helper() -> i32 {
        7
    }

    pub fn scale(value: i32) -> i32 {
        value * 3
    }
}

/// A type with the name of one the runtime exports.
#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    low: i32,
    high: i32,
}

impl Range {
    fn width(&self) -> i32 {
        self.high - self.low
    }
}

/// A function with the name of one the runtime exports.
fn format(value: i32) -> String {
    let rendered = std::format!("<{value}>");
    rendered
}

/// Locals with the names of runtime functions the same body calls.
#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the local named `some` has to hold an option the body then reads"
)]
fn runtime_names_as_locals(input: &str) -> Result<i32, String> {
    let ok = input.len();
    let err = "no digits";
    let some = Some(ok);
    let panic = 2;
    let parsed: i32 = input.parse().map_err(|_| err.to_string())?;
    let total = parsed + panic + i32::try_from(some.unwrap_or(0)).unwrap_or(0);
    Ok(total)
}

/// The first use of `helpers::helper` binds it for the module.
fn first_use() -> i32 {
    helpers::helper()
}

/// A later function names a local the same and still reaches the function by its path.
fn local_beside_an_import() -> i32 {
    let helper = 100;
    let scale = 2;
    helper + helpers::helper() + helpers::scale(scale)
}

/// Names of the shape the compiler makes up for its own parameters and temporaries.
fn compiler_shaped_names() -> i32 {
    let dictionary0 = 1;
    let argument = 2;
    let argument = argument + 3;
    let argument = argument * 2;
    let ordering = 4;
    let matched = 5;
    let value = [dictionary0, argument, ordering, matched]
        .iter()
        .map(|argument| argument + 1)
        .sum::<i32>();
    match value.cmp(&20) {
        std::cmp::Ordering::Less => value,
        std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => value + ordering,
    }
}

const N: usize = 2;

/// A const parameter with the name of a constant of the module.
struct Row<const N: usize> {
    cells: [i32; N],
}

impl<const N: usize> Row<N> {
    fn filled(value: i32) -> Self {
        Row { cells: [value; N] }
    }

    fn width(&self) -> usize {
        N
    }
}

/// A function with a const parameter of its own, read as a length and as a value.
fn repeated<const N: usize>(value: i32) -> ([i32; N], usize) {
    ([value; N], N * 2)
}

/// A type parameter with the name of a type the runtime exports.
fn first_of<Option: Clone>(values: &[Option]) -> std::option::Option<Option> {
    values.first().cloned()
}

/// A shadowed loop label and a loop in a loop.
fn labels() -> i32 {
    let mut total = 0;
    'outer: for row in 0..4 {
        for column in 0..4 {
            if column > row {
                continue 'outer;
            }
            if row == 3 {
                break 'outer;
            }
            total += row * 10 + column;
        }
    }
    total
}

pub fn main() {
    let range = Range { low: 2, high: 9 };
    println!("range {:?} is {} wide", range, range.width());
    let builtin: Vec<i32> = (0..3).collect();
    println!("std range {builtin:?}");
    println!("format {}", format(5));
    println!("locals {:?}", runtime_names_as_locals("40"));
    println!("locals {:?}", runtime_names_as_locals("x"));
    println!("imports {} {}", first_use(), local_beside_an_import());
    println!("shapes {}", compiler_shaped_names());
    let three = Row::<3>::filled(4);
    let two = Row::<N>::filled(1);
    println!(
        "const {:?} {} {:?} {} {N}",
        three.cells,
        three.width(),
        two.cells,
        two.width()
    );
    println!("const fn {:?} {:?}", repeated::<3>(4), repeated::<N>(1));
    let inferred: ([i32; 4], usize) = repeated(9);
    println!("const fn inferred {inferred:?}");
    println!("type {:?} {:?}", first_of(&[7, 8]), first_of::<String>(&[]));
    println!("labels {}", labels());
}
