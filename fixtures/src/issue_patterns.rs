#[derive(Debug, PartialEq)]
enum Shape {
    Circle(i32),
    Rectangle { width: i32, height: i32 },
    Empty,
}

#[derive(Debug, PartialEq)]
enum Color {
    Red,
    Blue,
}

fn option_match(value: Option<i32>) -> i32 {
    match value {
        None => 0,
        Some(number) if std::hint::black_box(number == 0) => number,
        Some(number) => number,
    }
}

fn pop_all(mut values: Vec<i32>) -> (Vec<i32>, i32) {
    let mut popped = Vec::new();
    let mut total = 0;
    while let Some(value) = values.pop() {
        total += value;
        popped.push(value);
    }
    (popped, total)
}

fn area(shape: &Shape) -> i32 {
    match shape {
        Shape::Circle(radius) => radius * radius * 3,
        Shape::Rectangle { width, height } => width * height,
        Shape::Empty => 0,
    }
}

fn unit_option(value: Option<()>) -> &'static str {
    match value {
        Some(()) => "some unit",
        None => "none",
    }
}

pub fn main() {
    for value in [None, Some(0), Some(5)] {
        println!("option match {value:?} = {:?}", option_match(value));
    }
    println!("pop all = {:?}", pop_all(vec![1, 2, 3]));
    println!("pop empty = {:?}", pop_all(Vec::new()));
    for shape in [
        Shape::Circle(3),
        Shape::Rectangle {
            width: 4,
            height: 5,
        },
        Shape::Empty,
    ] {
        println!("area {shape:?} = {:?}", area(&shape));
    }
    let empty = Shape::Empty;
    println!("unit variant value = {:?}", empty);
    println!("unit variant equal = {:?}", empty == Shape::Empty);
    println!("unit variant unequal = {:?}", Color::Red == Color::Blue);
    for value in [None, Some(())] {
        println!("option unit {value:?} = {:?}", unit_option(value));
    }

    for value in [None, Some(None), Some(Some(7))] {
        println!("nested option = {:?}", value);
    }
    println!("option unit debug = {:?} {:?}", Some(()), None::<()>);

    for value in [Some(2), None] {
        println!("map {value:?} = {:?}", value.map(|number| number * 3));
        println!(
            "and_then {value:?} = {:?}",
            value.and_then(|number| if number > 0 { Some(number + 1) } else { None })
        );
        println!(
            "filter {value:?} = {:?}",
            value.filter(|number| *number % 2 == 0)
        );
        println!(
            "unwrap_or_else {value:?} = {:?}",
            value.unwrap_or_else(|| std::hint::black_box(9))
        );
        println!(
            "ok_or_else {value:?} = {:?}",
            value.ok_or_else(|| "missing".to_string())
        );
        println!("as_ref {value:?} = {:?}", value.as_ref());
    }
    for value in [Some("rust".to_string()), None] {
        println!(
            "string map {value:?} = {:?}",
            value.clone().map(|text| text.to_uppercase())
        );
        println!(
            "string and_then {value:?} = {:?}",
            value
                .clone()
                .and_then(|text| text.strip_prefix('r').map(str::to_string))
        );
        println!(
            "string filter {value:?} = {:?}",
            value.clone().filter(|text| text.len() == 4)
        );
        println!(
            "string fallback {value:?} = {:?}",
            value
                .clone()
                .unwrap_or_else(|| std::hint::black_box("fallback".to_string()))
        );
        println!(
            "string ok_or_else {value:?} = {:?}",
            value.clone().ok_or_else(|| "missing string".to_string())
        );
        println!("string as_ref {value:?} = {:?}", value.as_ref());
    }
    for value in [Some(vec![1, 2]), None] {
        println!(
            "vec map {value:?} = {:?}",
            value.clone().map(|items| items.len())
        );
        println!(
            "vec and_then {value:?} = {:?}",
            value.clone().and_then(|items| items.first().copied())
        );
        println!(
            "vec filter {value:?} = {:?}",
            value.clone().filter(|items| !items.is_empty())
        );
        println!("vec as_ref {value:?} = {:?}", value.as_ref());
    }

    let mut number = Some(4);
    println!("take number = {:?}", number.take());
    println!("after take number = {:?}", number);
    let mut text = Some("rust".to_string());
    println!("take string = {:?}", text.take());
    println!("after take string = {:?}", text);
    let mut vector = Some(vec![4, 5]);
    println!("take vec = {:?}", vector.take());
    println!("after take vec = {:?}", vector);
    println!(
        "default i32 = {:?}",
        std::hint::black_box(None::<i32>).unwrap_or_default()
    );
    println!(
        "default string = {:?}",
        std::hint::black_box(None::<String>).unwrap_or_default()
    );
    println!(
        "default vec = {:?}",
        std::hint::black_box(None::<Vec<i32>>).unwrap_or_default()
    );
    println!(
        "result unwrap_or = {:?}",
        std::hint::black_box(Ok::<i32, &str>(1)).unwrap_or(9)
    );
    for source in ["12", "bad"] {
        println!(
            "parse unwrap_or {source:?} = {:?}",
            source.parse::<i32>().unwrap_or(-1)
        );
    }
}
