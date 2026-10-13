// Test file focused on Option<T> type handling

pub fn test_basic_if_let_some(maybe_number: Option<i32>) -> String {
    if let Some(value) = maybe_number {
        format!("Got number: {}", value)
    } else {
        "No number".to_string()
    }
}

pub fn test_basic_if_let_none(maybe_number: Option<i32>) -> String {
    if maybe_number.is_none() {
        "Value is None".to_string()
    } else {
        "Value exists".to_string()
    }
}

pub fn test_match_option_simple(maybe_text: Option<String>) -> String {
    match maybe_text {
        Some(text) => format!("Text: {}", text),
        None => "No text".to_string(),
    }
}

pub fn test_match_option_with_guard(maybe_age: Option<i32>) -> String {
    match maybe_age {
        Some(age) if age >= 18 => "Adult".to_string(),
        Some(age) if age < 18 => "Minor".to_string(),
        Some(age) => format!("Age: {}", age),
        None => "Age unknown".to_string(),
    }
}

pub fn test_nested_option(maybe_maybe_value: Option<Option<i32>>) -> String {
    match maybe_maybe_value {
        Some(Some(value)) => format!("Nested value: {}", value),
        Some(None) => "Inner None".to_string(),
        None => "Outer None".to_string(),
    }
}

pub fn test_option_tuple(maybe_pair: Option<(i32, String)>) -> String {
    match maybe_pair {
        Some((number, text)) => format!("Pair: {} and {}", number, text),
        None => "No pair".to_string(),
    }
}

pub fn test_option_in_if_let_chain(first: Option<i32>, second: Option<String>) -> String {
    if let Some(num) = first {
        if let Some(text) = second {
            format!("Both: {} and {}", num, text)
        } else {
            format!("Only number: {}", num)
        }
    } else {
        "No number".to_string()
    }
}

pub fn test_option_parameter_destructuring(option: Option<i32>) -> i32 {
    match option {
        Some(value) => value * 2,
        None => 0,
    }
}

pub fn test_multiple_option_match(first: Option<i32>, second: Option<i32>) -> String {
    match (first, second) {
        (Some(a), Some(b)) => format!("Both values: {} and {}", a, b),
        (Some(a), None) => format!("First only: {}", a),
        (None, Some(b)) => format!("Second only: {}", b),
        (None, None) => "No values".to_string(),
    }
}

pub fn test_option_unwrap_or(maybe_value: Option<i32>) -> i32 {
    maybe_value.unwrap_or_default()
}

pub fn test_option_map_like(maybe_string: Option<String>) -> Option<usize> {
    maybe_string.map(|s| s.len())
}

pub fn test_option_and_then_like(maybe_num: Option<i32>) -> Option<String> {
    match maybe_num {
        Some(n) if n > 0 => Some(format!("Positive: {}", n)),
        Some(_) => Some("Non-positive".to_string()),
        None => None,
    }
}

pub fn test_option_with_struct(maybe_user: Option<User>) -> String {
    match maybe_user {
        Some(User { name, age }) => format!("User: {} ({})", name, age),
        None => "No user".to_string(),
    }
}

pub struct User {
    pub name: String,
    pub age: i32,
}

pub fn test_option_is_some_none(maybe_value: Option<i32>) -> (bool, bool) {
    let is_some = maybe_value.is_some();

    let is_none = maybe_value.is_none();

    (is_some, is_none)
}

pub fn test_option_take_like(maybe_value: &mut Option<i32>) -> Option<i32> {
    match maybe_value {
        Some(_) => {
            let value = *maybe_value;
            *maybe_value = None;
            value
        }
        None => None,
    }
}

pub fn main() {
    for value in [Some(42), None] {
        println!(
            "test_basic_if_let_some({value:?}) = {:?}",
            test_basic_if_let_some(value)
        );
        println!(
            "test_basic_if_let_none({value:?}) = {:?}",
            test_basic_if_let_none(value)
        );
        println!(
            "test_option_parameter_destructuring({value:?}) = {:?}",
            test_option_parameter_destructuring(value)
        );
        println!(
            "test_option_unwrap_or({value:?}) = {:?}",
            test_option_unwrap_or(value)
        );
        println!(
            "test_option_is_some_none({value:?}) = {:?}",
            test_option_is_some_none(value)
        );
    }
    for value in [Some("hello".to_string()), None] {
        println!(
            "test_match_option_simple(value) = {:?}",
            test_match_option_simple(value)
        );
    }
    for value in [Some(17), Some(18), Some(65), None] {
        println!(
            "test_match_option_with_guard({value:?}) = {:?}",
            test_match_option_with_guard(value)
        );
    }
    for value in [Some(Some(10)), Some(None), None] {
        println!(
            "test_nested_option({value:?}) = {:?}",
            test_nested_option(value)
        );
    }
    println!(
        "test_option_tuple(Some) = {:?}",
        test_option_tuple(Some((42, "hello".to_string())))
    );
    println!("test_option_tuple(None) = {:?}", test_option_tuple(None));
    println!(
        "test_option_in_if_let_chain(both) = {:?}",
        test_option_in_if_let_chain(Some(10), Some("world".to_string()))
    );
    println!(
        "test_option_in_if_let_chain(first) = {:?}",
        test_option_in_if_let_chain(Some(10), None)
    );
    println!(
        "test_option_in_if_let_chain(neither) = {:?}",
        test_option_in_if_let_chain(None, None)
    );
    for pair in [
        (Some(1), Some(2)),
        (Some(1), None),
        (None, Some(2)),
        (None, None),
    ] {
        println!(
            "test_multiple_option_match({pair:?}) = {:?}",
            test_multiple_option_match(pair.0, pair.1)
        );
    }
    println!(
        "test_option_map_like(Some) = {:?}",
        test_option_map_like(Some("abc".to_string()))
    );
    println!(
        "test_option_map_like(None) = {:?}",
        test_option_map_like(None)
    );
    for value in [Some(2), Some(-1), None] {
        println!(
            "test_option_and_then_like({value:?}) = {:?}",
            test_option_and_then_like(value)
        );
    }
    println!(
        "test_option_with_struct(Some) = {:?}",
        test_option_with_struct(Some(User {
            name: "Ada".to_string(),
            age: 30
        }))
    );
    println!(
        "test_option_with_struct(None) = {:?}",
        test_option_with_struct(None)
    );
    let mut taken = Some(9);
    println!(
        "test_option_take_like(Some) = {:?}",
        test_option_take_like(&mut taken)
    );
    println!("option_after_take = {:?}", taken);
    println!(
        "test_option_take_like(None) = {:?}",
        test_option_take_like(&mut taken)
    );
}
