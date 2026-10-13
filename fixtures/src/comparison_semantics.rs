// Rust orders text by its UTF-8 bytes: a scalar above U+FFFF sorts after every scalar below
// it, which is the opposite of comparing UTF-16 code units.
const BELOW: &str = "\u{ffff}";
const ABOVE: &str = "\u{10000}";

#[derive(Debug, Clone, Copy)]
struct Tag(char);

impl PartialEq for Tag {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

#[derive(Debug, PartialEq)]
struct Label {
    tag: Tag,
    weight: u8,
}

#[derive(Debug, PartialEq, PartialOrd)]
struct Version {
    major: u32,
    name: &'static str,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Level {
    Low,
    Mid(u8),
    High { boost: i8 },
}

fn text_order() {
    println!("text lt = {} {}", BELOW < ABOVE, ABOVE < BELOW);
    println!(
        "text max = {} {}",
        std::cmp::max(BELOW, ABOVE).len(),
        BELOW.max(ABOVE).len()
    );
    println!(
        "text min = {} {}",
        std::cmp::min(BELOW, ABOVE).len(),
        ABOVE.min(BELOW).len()
    );
    println!("text cmp = {:?} {:?}", BELOW.cmp(ABOVE), ABOVE.cmp(BELOW));
    let owned_below = String::from(BELOW);
    let owned_above = String::from(ABOVE);
    println!(
        "string = {} {:?}",
        owned_below < owned_above,
        owned_below.cmp(&owned_above)
    );
    println!(
        "string max = {}",
        std::cmp::max(owned_below, owned_above).len()
    );
    let mut words = [ABOVE, "b", BELOW, "a"];
    words.sort();
    let lengths: Vec<usize> = words.iter().map(|word| word.len()).collect();
    println!("sorted = {lengths:?}");
}

fn option_order() {
    let none: Option<&str> = None;
    let other_none: Option<&str> = None;
    let below = Some(BELOW);
    let above = Some(ABOVE);
    println!(
        "option lt = {} {} {}",
        below < above,
        none < below,
        below < none
    );
    println!(
        "option le = {} {} {}",
        below <= above,
        none <= other_none,
        below <= none
    );
    println!(
        "option gt = {} {} {}",
        below > above,
        none > below,
        below > none
    );
    println!(
        "option ge = {} {} {}",
        below >= above,
        none >= other_none,
        none >= below
    );
    println!(
        "option cmp = {:?} {:?}",
        below.cmp(&above),
        none.cmp(&below)
    );
    println!("option max = {:?}", below.max(above).map(str::len));

    let nested: [Option<Option<i32>>; 3] = [None, Some(None), Some(Some(-1))];
    for left in nested {
        for right in nested {
            print!("{}{}", u8::from(left < right), u8::from(left >= right));
        }
    }
    println!();

    let first = Some((1, "b"));
    let second = Some((1, "a"));
    let missing: Option<(i32, &str)> = None;
    println!(
        "pairs = {} {} {}",
        first > second,
        missing < second,
        first.max(second) == first
    );
    let zero = Some(0);
    let no_number: Option<i32> = None;
    println!(
        "zero = {} {} {}",
        zero > no_number,
        zero >= no_number,
        no_number <= zero
    );
}

fn float_order() {
    let nan = f64::NAN;
    let other_nan = f64::NAN;
    println!(
        "float cmp = {:?} {:?} {:?}",
        1.0f64.partial_cmp(&2.0),
        nan.partial_cmp(&1.0),
        0.0f64.partial_cmp(&-0.0)
    );
    println!("float max = {} {}", nan.max(1.0), 1.0f64.max(nan));
    println!(
        "float lt = {} {} {}",
        nan < 1.0,
        nan >= 1.0,
        nan != other_nan
    );
    let some_nan = Some(nan);
    let no_float: Option<f64> = None;
    println!(
        "option float = {} {} {} {}",
        some_nan < Some(1.0),
        some_nan >= Some(1.0),
        no_float < some_nan,
        some_nan == Some(other_nan)
    );
}

fn user_equality() {
    let upper = Tag('A');
    let lower = Tag('a');
    let no_tag: Option<Tag> = None;
    println!("tag = {} {}", upper == lower, upper != Tag('b'));
    println!(
        "option tag = {} {}",
        Some(upper) == Some(lower),
        Some(upper) != no_tag
    );
    let left = Label {
        tag: upper,
        weight: 1,
    };
    let right = Label {
        tag: lower,
        weight: 1,
    };
    let heavier = Label {
        tag: lower,
        weight: 2,
    };
    println!("label = {} {}", left == right, left == heavier);
    println!("tuple = {}", (upper, 1) == (lower, 1));
    println!("vec = {}", vec![upper, lower] == vec![lower, upper]);
    println!("array = {}", [upper] == [lower]);
    println!("contains = {}", [Tag('x'), Tag('Y')].contains(&Tag('y')));
}

fn derived_order() {
    let old = Version {
        major: 1,
        name: ABOVE,
    };
    let new = Version {
        major: 1,
        name: BELOW,
    };
    println!("version = {} {:?}", old > new, old.partial_cmp(&new));
    let levels = [
        Level::High { boost: -1 },
        Level::Mid(200),
        Level::Low,
        Level::Mid(3),
    ];
    let mut sorted = levels;
    sorted.sort();
    println!("levels = {sorted:?}");
    println!(
        "level = {} {} {:?}",
        Level::Low < Level::Mid(0),
        Level::Mid(9) < Level::Mid(10),
        Level::High { boost: 1 }.cmp(&Level::High { boost: -1 })
    );
    println!(
        "level max = {:?} {:?}",
        levels.iter().max(),
        std::cmp::max(Level::Mid(1), Level::Low)
    );
    println!(
        "clamp = {:?}",
        Level::High { boost: 0 }.clamp(Level::Low, Level::Mid(5))
    );
}

pub fn main() {
    text_order();
    option_order();
    float_order();
    user_equality();
    derived_order();
}
