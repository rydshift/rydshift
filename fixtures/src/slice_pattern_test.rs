pub fn test_slice_patterns(arr: &[i32]) -> String {
    match arr {
        [] => "empty".to_string(),
        [first] => format!("single: {}", first),
        [first, second] => format!("pair: {}, {}", first, second),
        [first, rest @ ..] => format!("first {} with {} rest", first, rest.len()),
    }
}

pub fn test_slice_first_last(arr: &[i32]) -> String {
    match arr {
        [first, .., last] => format!("first: {}, last: {}", first, last),
        [single] => format!("single: {}", single),
        [] => "empty".to_string(),
    }
}

pub fn main() {
    let a = vec![1, 2, 3, 4, 5];
    let b = vec![1];
    let pair = vec![1, 2];
    let c: Vec<i32> = vec![];

    println!("{}", test_slice_patterns(&a));
    println!("{}", test_slice_patterns(&b));
    println!(
        "test_slice_patterns(pair) = {:?}",
        test_slice_patterns(&pair)
    );
    println!("{}", test_slice_patterns(&c));

    println!("{}", test_slice_first_last(&a));
    println!("{}", test_slice_first_last(&b));
    println!(
        "test_slice_first_last(pair) = {:?}",
        test_slice_first_last(&pair)
    );
    println!("{}", test_slice_first_last(&c));
}
