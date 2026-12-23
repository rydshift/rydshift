//! Covers: fixtures_addresses::shared_addresses.
//! The addresses of shared references to values held by value: a parameter's, compared with the
//! address of the place it was made of, written by `{:p}` and cast to an integer; one a function
//! gives back, one a local is given again, one of a field at its offset in the value, two of the
//! same place and of two places compared by `ptr::eq`, one handed through a reference local, and
//! those of temporaries, one of a field of a value reached through a reference, ranges of a shared
//! slice, and borrows rustc promotes to constants, each in one place however often it is made.

use std::ptr;

#[derive(Clone, Copy)]
struct Spot {
    across: u16,
    down: u16,
}

fn shown(value: &u16) -> String {
    format!("{value:p}")
}

fn address(value: &u16) -> usize {
    (&raw const *value).addr()
}

fn same(first: &Spot, second: &Spot) -> bool {
    ptr::eq(first, second)
}

fn pick<'a>(first: &'a u16, second: &'a u16, which: bool) -> &'a u16 {
    if which { first } else { second }
}

fn handed(value: &u16) -> bool {
    let kept = value;
    shown(kept) == shown(value)
}

fn parameters() {
    let width: u16 = 7;
    let height: u16 = 7;
    println!(
        "shown {} {}",
        shown(&width) == format!("{:p}", &width),
        shown(&width) == shown(&height)
    );
    println!(
        "address {} {}",
        address(&width) == ptr::from_ref(&width).addr(),
        address(&width) == address(&height)
    );
    println!("handed {}", handed(&width));
}

fn compared() {
    let spot = Spot { across: 1, down: 2 };
    let other = spot;
    println!(
        "same {} {} {}",
        same(&spot, &spot),
        same(&spot, &other),
        spot.across + other.down
    );
}

fn given_back() {
    let first: u16 = 3;
    let second: u16 = 3;
    let picked = pick(&first, &second, true);
    println!(
        "picked {} {} {}",
        ptr::eq(picked, &first),
        ptr::eq(picked, &second),
        *picked
    );
    let mut kept = &first;
    println!("kept {}", ptr::eq(kept, &first));
    kept = &second;
    println!("again {} {}", ptr::eq(kept, &second), *kept);
}

fn fields() {
    let spot = Spot { across: 4, down: 5 };
    let across = ptr::from_ref(&spot.across).addr();
    let down = ptr::from_ref(&spot.down).addr();
    let whole = ptr::from_ref(&spot).addr();
    println!(
        "fields {} {}",
        down.wrapping_sub(whole) == std::mem::offset_of!(Spot, down),
        across.wrapping_sub(whole) == std::mem::offset_of!(Spot, across)
    );
    println!("read {}", shown(&spot.down) == format!("{:p}", &spot.down));
}

/// Whether `spot` lies where a pointer made of it again does.
fn stays(spot: &Spot) -> bool {
    ptr::eq(spot, spot)
}

/// Temporaries alive at once lie apart, and each lies where it is for as long as it lives.
fn temporaries(across: u16) {
    println!(
        "temporaries {} {} {}",
        same(&Spot { across, down: 1 }, &Spot { across, down: 1 }),
        stays(&Spot { across, down: 2 }),
        shown(&across.wrapping_add(1)) == shown(&across.wrapping_add(1))
    );
}

/// What holds a spot beside what makes it an object of its own.
struct Holder {
    name: String,
    spot: Spot,
}

/// The spot `holder` holds, as a reference to where it lies in it.
fn spot_of(holder: &Holder) -> &Spot {
    &holder.spot
}

/// The address of a field of a value reached through a reference, at its offset in the value.
fn held() {
    let holder = Holder {
        name: "held".to_owned(),
        spot: Spot { across: 8, down: 9 },
    };
    let whole = ptr::from_ref(&holder).addr();
    let spot = spot_of(&holder);
    println!(
        "held {} {} {} {}",
        ptr::from_ref(spot).addr().wrapping_sub(whole) == std::mem::offset_of!(Holder, spot),
        shown(&spot.down) == format!("{:p}", &holder.spot.down),
        same(spot, &holder.spot),
        holder.name
    );
}

/// Ranges of a shared slice lie where their elements do in it.
fn slices() {
    let values = [1u16, 2, 3, 4];
    let whole: &[u16] = &values;
    let tail = &whole[1..];
    let again = &whole[1..];
    println!(
        "slices {} {} {}",
        ptr::eq(tail, again),
        format!("{tail:p}") == format!("{again:p}"),
        format!("{whole:p}") == format!("{tail:p}")
    );
    let middle = &tail[..2];
    println!("within {} {}", ptr::eq(middle, &whole[1..3]), middle.len());
}

/// A borrow of a constant expression, which rustc promotes to a constant of its own.
fn seven() -> &'static u16 {
    &7
}

/// A promoted borrow lies in one static however often it is made, and wherever it is read.
fn promoted() {
    let first = seven();
    let second = seven();
    let mut seen = Vec::new();
    for _ in 0..3 {
        let spot: &Spot = &Spot { across: 1, down: 2 };
        seen.push(ptr::from_ref(spot).addr());
    }
    println!(
        "promoted {} {} {} {}",
        ptr::eq(first, second),
        shown(first) == shown(second),
        seen.windows(2).all(|pair| pair.first() == pair.last()),
        *first + second
    );
}

pub fn main() {
    parameters();
    compared();
    given_back();
    fields();
    temporaries(6);
    held();
    slices();
    promoted();
}
