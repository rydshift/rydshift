use std::collections::HashMap;

fn add_offset(offset: i32) -> impl Fn(i32) -> i32 {
    move |value| value + offset
}

fn counter(start: i32, step: i32) -> impl FnMut() -> i32 {
    let mut value = start;
    move || {
        let result = value;
        value += step;
        result
    }
}

fn boxed_scale(scale: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value * scale)
}

fn compose<A, B, C, F, G>(outer: F, inner: G) -> impl Fn(A) -> C
where
    F: Fn(B) -> C,
    G: Fn(A) -> B,
{
    move |value| outer(inner(value))
}

fn curry_add(left: i32) -> impl Fn(i32) -> i32 {
    move |right| left + right
}

fn consume_once(prefix: String) -> impl FnOnce(String) -> String {
    move |suffix| prefix + &suffix
}

struct Memoizer<F>
where
    F: Fn(u64) -> u64,
{
    calculation: F,
    cache: HashMap<u64, u64>,
}

impl<F> Memoizer<F>
where
    F: Fn(u64) -> u64,
{
    fn new(calculation: F) -> Self {
        Self {
            calculation,
            cache: HashMap::new(),
        }
    }

    fn value(&mut self, argument: u64) -> u64 {
        *self
            .cache
            .entry(argument)
            .or_insert_with(|| (self.calculation)(argument))
    }
}

fn factorial(number: u64) -> u64 {
    if number < 2 {
        1
    } else {
        number * factorial(number - 1)
    }
}

fn call_recursive(function: fn(u64) -> u64, number: u64) -> u64 {
    function(number)
}

fn fold_down(number: u64, combine: &dyn Fn(u64, u64) -> u64) -> u64 {
    if number == 0 {
        0
    } else {
        combine(number, fold_down(number - 1, combine))
    }
}

#[derive(Debug)]
struct Event {
    name: String,
    amount: i32,
}

type Listener = Box<dyn FnMut(&Event)>;
type Comparator = Box<dyn Fn(&str, &str) -> std::cmp::Ordering>;

#[derive(Default)]
struct EventBus {
    listeners: Vec<Listener>,
}

impl EventBus {
    fn subscribe(&mut self, listener: impl FnMut(&Event) + 'static) {
        self.listeners.push(Box::new(listener));
    }

    fn emit(&mut self, event: &Event) {
        for listener in &mut self.listeners {
            listener(event);
        }
    }
}

pub fn main() {
    let plus_three = add_offset(3);
    let times_four = boxed_scale(4);
    let pipeline = compose(
        |value| format!("value={value}"),
        move |value| times_four(plus_three(value)),
    );
    println!("compose {}", pipeline(5));
    println!("curry {}", curry_add(12)(30));

    let mut next = counter(10, 3);
    println!("counter {} {} {}", next(), next(), next());
    let owned = consume_once("hello ".to_owned());
    println!("once {}", owned("world".to_owned()));

    let mut calculator: HashMap<String, Box<dyn Fn(f64, f64) -> f64>> = HashMap::new();
    calculator.insert("add".to_owned(), Box::new(|left, right| left + right));
    calculator.insert("sub".to_owned(), Box::new(|left, right| left - right));
    calculator.insert("mul".to_owned(), Box::new(|left, right| left * right));
    calculator.insert("div".to_owned(), Box::new(|left, right| left / right));
    for name in ["add", "sub", "mul", "div"] {
        if let Some(operation) = calculator.get(name) {
            println!("calc {name} {:.2}", operation(9.0, 4.0));
        }
    }

    let mut values = [1, 2, 3, 4];
    let mut running = 0;
    for value in &mut values {
        let mut update = || {
            running += *value;
            *value += running;
        };
        update();
    }
    println!("captured {:?} {running}", values);

    let calls = std::cell::Cell::new(0);
    let mut squares = Memoizer::new(|number| {
        calls.set(calls.get() + 1);
        number * number
    });
    println!(
        "memo {} {} {}",
        squares.value(9),
        squares.value(9),
        squares.value(4)
    );
    println!("memo calls {}", calls.get());
    println!(
        "recursive {} {}",
        call_recursive(factorial, 6),
        fold_down(5, &|value, rest| value + rest)
    );

    let mut words = vec!["pear", "fig", "banana", "kiwi", "plum"];
    let comparators: Vec<Comparator> = vec![
        Box::new(|left, right| left.len().cmp(&right.len()).then(left.cmp(right))),
        Box::new(|left, right| right.cmp(left)),
    ];
    words.sort_by(|left, right| comparators[0](left, right));
    println!("sort length {:?}", words);
    words.sort_by(|left, right| comparators[1](left, right));
    println!("sort reverse {:?}", words);

    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let total = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut bus = EventBus::default();
    let listener_log = std::rc::Rc::clone(&log);
    bus.subscribe(move |event| listener_log.borrow_mut().push(event.name.clone()));
    let listener_total = std::rc::Rc::clone(&total);
    bus.subscribe(move |event| listener_total.set(listener_total.get() + event.amount));
    bus.emit(&Event {
        name: "open".to_owned(),
        amount: 2,
    });
    bus.emit(&Event {
        name: "close".to_owned(),
        amount: 5,
    });
    println!("events {:?} {}", log.borrow(), total.get());
}

pub fn panic_case_missing_operation() {
    let calculator: HashMap<String, Box<dyn Fn(f64, f64) -> f64>> = HashMap::new();
    let operation = calculator.get("power").expect("operation must exist");
    println!("{}", operation(2.0, 8.0));
}
