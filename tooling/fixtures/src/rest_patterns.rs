//! Rest bindings of slice and array patterns: read behind an option that may be `None`, and
//! written through when bound by mutable reference.

fn shared_rest(held: &Option<[i32; 4]>) -> i32 {
    if let Some([first, rest @ .., last]) = held {
        first + rest[0] * 10 + rest[1] * 100 + last * 1000
    } else {
        -1
    }
}

fn vec_rest(held: &mut Option<Vec<i32>>) -> i32 {
    match held.as_deref_mut() {
        Some([first, rest @ .., last]) => {
            *first += 1;
            for value in rest.iter_mut() {
                *value *= 2;
            }
            *last += 1;
            i32::try_from(rest.len()).unwrap_or(-1)
        }
        Some([only]) => {
            *only = -*only;
            -1
        }
        Some([]) => -2,
        None => -3,
    }
}

fn shared_rest_of_mutable(values: &mut [i32]) -> usize {
    if let [first, ref rest @ ..] = *values {
        usize::try_from(first).unwrap_or(0) + rest.len()
    } else {
        0
    }
}

fn mutable_rest_of_mutable(values: &mut [i32]) -> usize {
    if let [first, rest @ ..] = values {
        *first += 1;
        if let [inner, ..] = rest {
            *inner += 50;
        }
        rest.len()
    } else {
        0
    }
}

fn tail_of_tail(values: &mut [i32]) -> i32 {
    match values {
        [_, middle @ .., _] => match middle {
            [_, inner @ ..] => {
                for value in inner.iter_mut() {
                    *value += 1000;
                }
                i32::try_from(inner.len()).unwrap_or(-1)
            }
            [] => -1,
        },
        _ => -2,
    }
}

pub fn main() {
    let mut whole = vec![1, 2, 3, 4];
    println!(
        "{} {} {}",
        shared_rest_of_mutable(&mut whole[1..]),
        mutable_rest_of_mutable(&mut whole[1..]),
        mutable_rest_of_mutable(&mut whole[4..])
    );
    println!("{:?}", whole);
    println!(
        "{} {}",
        shared_rest(&Some([1, 2, 3, 4])),
        shared_rest(&None)
    );
    let mut long = Some(vec![1, 2, 3, 4, 5]);
    let mut single = Some(vec![7]);
    let mut none = None;
    let mut bare = Some(Vec::new());
    println!(
        "{} {} {} {}",
        vec_rest(&mut long),
        vec_rest(&mut single),
        vec_rest(&mut bare),
        vec_rest(&mut none)
    );
    println!("{:?} {:?} {:?} {:?}", long, single, bare, none);
    let mut wide = [1, 2, 3, 4, 5, 6];
    println!(
        "{} {} {}",
        tail_of_tail(&mut wide),
        tail_of_tail(&mut wide[..2]),
        tail_of_tail(&mut wide[..1])
    );
    println!("{:?}", wide);
}
