#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub horizontal: i32,
    pub vertical: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub name: String,
    pub score: i32,
}

#[derive(Debug, Default)]
pub struct Holder {
    pub text: String,
    pub value: i32,
}

pub fn bump(value: &mut i32) {
    *value += 1;
}

pub fn bumped_places() -> (i32, Point, Vec<i32>) {
    let mut local = 1;
    let mut point = Point {
        horizontal: 2,
        vertical: 3,
    };
    let mut values = vec![4, 5, 6];
    bump(&mut local);
    bump(&mut point.horizontal);
    bump(&mut values[1]);
    (local, point, values)
}

pub fn copied_point() -> (Point, Point) {
    let original = Point {
        horizontal: 1,
        vertical: 2,
    };
    let mut changed = original;
    changed.horizontal = 9;
    (original, changed)
}

pub fn consume_record(mut record: Record) -> Record {
    record.score += 1;
    record
}

pub fn update_point() -> (Point, Point) {
    let original = Point {
        horizontal: 1,
        vertical: 2,
    };
    let changed = Point {
        horizontal: 5,
        ..original
    };
    (original, changed)
}

pub fn swaps() -> (i32, i32, Point) {
    let mut left = 1;
    let mut right = 2;
    std::mem::swap(&mut left, &mut right);
    let mut point = Point {
        horizontal: 3,
        vertical: 4,
    };
    let old = std::mem::replace(&mut point.horizontal, 9);
    (left, right + old, point)
}

pub fn takes() -> (Holder, String, Vec<i32>) {
    let mut holder = Holder {
        text: "held".to_string(),
        value: 7,
    };
    let text = std::mem::take(&mut holder.text);
    let mut values = std::hint::black_box(vec![4, 5]);
    let old = std::mem::replace(&mut values[1], 9);
    (holder, text, vec![values[0], values[1], old])
}

pub fn memory_places() -> (String, String, Point, Vec<String>) {
    let mut local = "local".to_string();
    let taken_local = std::mem::take(&mut local);
    let replaced_local = std::mem::replace(&mut local, "replacement".to_string());
    let mut point = Point {
        horizontal: 1,
        vertical: 2,
    };
    std::mem::swap(&mut point.horizontal, &mut point.vertical);
    let _old_field = std::mem::replace(&mut point.horizontal, 8);
    let mut values = vec!["left".to_string(), "right".to_string()];
    let (left_values, right_values) = values.split_at_mut(1);
    std::mem::swap(&mut left_values[0], &mut right_values[0]);
    let taken_element = std::mem::take(&mut values[1]);
    values.push(taken_element);
    (taken_local, replaced_local, point, values)
}

pub fn mutate_all(mut values: Vec<i32>) -> Vec<i32> {
    for value in values.iter_mut() {
        *value += 1;
    }
    values
}

pub fn append_text(text: &mut String, suffix: &str) {
    text.push_str(suffix);
    text.push('!');
    text.insert(0, '[');
    *text += "]";
}

pub fn built_string(seed: &str) -> String {
    let mut text = seed.to_string();
    append_text(&mut text, " plus");
    text
}

pub fn cloned_vector() -> (Vec<i32>, Vec<i32>) {
    let original = vec![1, 2];
    let mut clone = original.clone();
    clone.push(3);
    (original, clone)
}

pub fn closure_captures() -> (i32, i32, i32) {
    let mut referenced = 2;
    let read = || referenced * 2;
    let first = read();
    referenced = 4;
    let copied = referenced;
    let moved = move || copied + 1;
    referenced = 8;
    (first, moved(), referenced)
}

pub fn nested_mutation() -> Vec<Vec<i32>> {
    let mut values = vec![vec![1, 2], vec![3]];
    values[0][1] = 9;
    values[1].push(4);
    values
}

pub fn replace_struct(target: &mut Record, replacement: Record) {
    *target = replacement;
}

pub fn main() {
    for _iteration in 0..3 {
        println!("bumped_places = {:?}", bumped_places());
    }
    println!("copied_point = {:?}", copied_point());
    for score in [0, 4, -2] {
        println!(
            "consume_record({score}) = {:?}",
            consume_record(Record {
                name: "item".to_string(),
                score
            })
        );
    }
    println!(
        "record equality true = {:?}",
        Record {
            name: "a".to_string(),
            score: 1
        } == Record {
            name: "a".to_string(),
            score: 1
        }
    );
    println!(
        "record equality false = {:?}",
        Record {
            name: "a".to_string(),
            score: 1
        } == Record {
            name: "b".to_string(),
            score: 1
        }
    );
    println!(
        "tuple equality = {:?}",
        (1, "a") == std::hint::black_box((1, "a"))
    );
    println!("update_point = {:?}", update_point());
    println!("swaps = {:?}", swaps());
    println!("takes = {:?}", takes());
    println!("memory_places = {:?}", memory_places());
    for values in [vec![], vec![0], vec![1, 2, 3]] {
        println!("mutate_all({values:?}) = {:?}", mutate_all(values.clone()));
    }
    for seed in ["", "start", "é"] {
        println!("built_string({seed:?}) = {:?}", built_string(seed));
    }
    println!("cloned_vector = {:?}", cloned_vector());
    println!("closure_captures = {:?}", closure_captures());
    println!("nested_mutation = {:?}", nested_mutation());
    let mut record = Record {
        name: "old".to_string(),
        score: 1,
    };
    replace_struct(
        &mut record,
        Record {
            name: "new".to_string(),
            score: 9,
        },
    );
    println!("replace_struct = {:?}", record);
    let mut locals = (String::from("left"), String::from("right"));
    std::mem::swap(&mut locals.0, &mut locals.1);
    println!("swap strings = {:?}", locals);
    for value in 0..20 {
        let mut current = value;
        bump(&mut current);
        println!("bump({value}) = {current}");
    }
}
