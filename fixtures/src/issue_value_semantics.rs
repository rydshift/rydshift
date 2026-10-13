use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Counter {
    value: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    left: Counter,
    right: Counter,
}

fn increment(value: &mut i32) {
    *value += 1;
}

fn copied_then_mutated(mut counter: Counter) -> Counter {
    counter.value = 99;
    counter
}

fn mutate_copy_argument(mut counter: Counter) {
    counter.value = 77;
    println!("inside copy argument = {:?}", counter);
}

pub fn main() {
    let mut scalar = 1;
    increment(&mut scalar);
    println!("mut scalar = {:?}", scalar);
    let scalar_ref = &scalar;
    println!("read scalar ref = {:?}", *scalar_ref + 1);

    let original = Counter { value: 1 };
    let changed = copied_then_mutated(original);
    println!("copy struct = {:?} {:?}", original, changed);
    mutate_copy_argument(original);
    println!("after copy argument = {:?}", original);

    let mut array = [Counter { value: 1 }, Counter { value: 2 }];
    let first = array[0];
    array[0].value = 9;
    println!("copy array = {:?} {:?}", first, array);
    println!("struct equality = {:?}", original == Counter { value: 1 });
    println!(
        "tuple equality = {:?}",
        (1, "x") == std::hint::black_box((1, "x"))
    );

    let pair = Pair {
        left: Counter { value: 2 },
        right: Counter { value: 3 },
    };
    let updated = Pair {
        left: Counter { value: 8 },
        ..pair
    };
    let nested = Pair {
        right: Counter { value: 10 },
        ..updated
    };
    println!("functional update = {:?} {:?} {:?}", pair, updated, nested);

    let mut left = Counter { value: 4 };
    let old = std::mem::replace(&mut left, Counter { value: 5 });
    println!("replace struct = {:?} {:?}", old, left);
    let mut first_number = 1;
    let mut second_number = 2;
    std::mem::swap(&mut first_number, &mut second_number);
    println!("swap scalar = {:?}", (first_number, second_number));
    let taken = std::mem::take(&mut first_number);
    println!("take scalar = {:?}", (taken, first_number));

    let mut counters = vec![Counter { value: 1 }, Counter { value: 2 }];
    for counter in &mut counters {
        counter.value += 10;
    }
    println!("iter mut structs = {:?}", counters);

    let mut text = String::new();
    text.push('a');
    text.push_str("bc");
    text.insert(1, '-');
    println!("string insert = {:?}", text);
    text.truncate(3);
    println!("string truncate = {:?}", text);
    text += "!";
    println!("string add assign = {:?}", text);
    text.clear();
    println!("string clear = {:?}", text);

    let nested_original = vec![vec![1, 2], vec![3]];
    let mut nested_clone = nested_original.clone();
    nested_clone[0][1] = 9;
    nested_clone[1].push(4);
    println!(
        "nested vec clone = {:?} {:?}",
        nested_original, nested_clone
    );

    let original_map = HashMap::from([("a".to_string(), vec![1, 2]), ("b".to_string(), vec![3])]);
    let mut cloned_map = original_map.clone();
    cloned_map.get_mut("a").unwrap().push(9);
    cloned_map.insert("c".to_string(), vec![4]);
    let mut original_pairs: Vec<_> = original_map.into_iter().collect();
    original_pairs.sort();
    let mut cloned_pairs: Vec<_> = cloned_map.into_iter().collect();
    cloned_pairs.sort();
    println!("map clone original = {:?}", original_pairs);
    println!("map clone changed = {:?}", cloned_pairs);
}
