use std::cell::RefCell;
use std::error::Error;
use std::fmt;
use std::pin::Pin;
use std::rc::Rc;

pub trait Named {
    fn name(&self) -> String;
}

pub trait Greeter: Named + fmt::Display + Unpin {
    fn greet(&self) -> String {
        format!("hello {}", self.name())
    }
}

pub struct Person(pub String);

impl Named for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

impl Drop for Person {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Greeter for Person {}

fn show(named: &dyn Named) -> String {
    named.name()
}

fn display(value: &dyn fmt::Display) -> String {
    format!("{value}")
}

fn upcasts() {
    let greeter: Box<dyn Greeter> = Box::new(Person("ann".to_string()));
    println!(
        "{} {} {} {}",
        greeter.greet(),
        show(&*greeter),
        greeter,
        display(&*greeter)
    );
    let named: Box<dyn Named> = greeter;
    println!("upcast box = {}", named.name());
}

fn counted_upcasts() {
    let greeter: Rc<dyn Greeter> = Rc::new(Person("rc".to_string()));
    let pinned = Pin::new(Rc::clone(&greeter));
    let pinned_display: Pin<Rc<dyn fmt::Display>> = pinned;
    drop(pinned_display);
    println!("dropped pinned rc upcast");
    let named = Rc::clone(&greeter) as Rc<dyn Named>;
    println!("upcast rc = {}", named.name());
    let displayed: Rc<dyn fmt::Display> = greeter;
    println!("display rc = {displayed}");
    drop(named);
    println!("one rc owner left");
}

pub trait Counter: fmt::Debug {
    fn bump(&mut self) -> u32;
    fn total(&self) -> u32;
}

pub trait TracedCounter: Counter {}

#[derive(Debug)]
pub struct Steps {
    label: String,
    count: u32,
}

impl Counter for Steps {
    fn bump(&mut self) -> u32 {
        self.count += 1;
        self.count
    }

    fn total(&self) -> u32 {
        self.count
    }
}

impl TracedCounter for Steps {}

fn generic_debug<Value: fmt::Debug + ?Sized>(value: &Value) -> String {
    format!("{value:?}")
}

fn transitive_formatting() {
    let steps = Steps {
        label: "traced".to_string(),
        count: 5,
    };
    let traced: &dyn TracedCounter = &steps;
    println!("transitive debug = {}", generic_debug(traced));
}

trait Source: Iterator<Item = u32> {
    fn source_name(&self) -> &'static str;
}

trait LayeredSource: Source {}

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let value = self.0;
        self.0 = self.0.saturating_sub(1);
        (value != 0).then_some(value)
    }
}

impl Source for Countdown {
    fn source_name(&self) -> &'static str {
        "countdown"
    }
}

impl LayeredSource for Countdown {}

fn iterator_supertrait() {
    let mut countdown = Countdown(3);
    let layered: &mut dyn LayeredSource = &mut countdown;
    println!("{} {:?}", layered.source_name(), layered.next());
    let source: &mut dyn Source = layered;
    let iterator: &mut dyn Iterator<Item = u32> = source;
    println!("upcast iterator = {:?}", iterator.next());
}

impl Drop for Steps {
    fn drop(&mut self) {
        println!("drop steps {} at {}", self.label, self.count);
    }
}

fn shared_trait_objects() {
    let concrete = Rc::new(RefCell::new(Steps {
        label: "walk".to_string(),
        count: 0,
    }));
    let shared: Rc<RefCell<dyn Counter>> = concrete.clone();
    let again = Rc::clone(&shared);
    println!("bump = {}", shared.borrow_mut().bump());
    println!("bump = {}", again.borrow_mut().bump());
    println!(
        "concrete sees {} with {} owners",
        concrete.borrow().count,
        Rc::strong_count(&concrete)
    );
    println!("debug through dyn = {:?}", shared.borrow());
    drop(again);
    drop(concrete);
    println!("owners left = {}", Rc::strong_count(&shared));
    println!("total = {}", shared.borrow().total());
}

fn boxed_drop_order() {
    let counters: Vec<Box<dyn Counter>> = vec![
        Box::new(Steps {
            label: "first".to_string(),
            count: 1,
        }),
        Box::new(Steps {
            label: "second".to_string(),
            count: 2,
        }),
    ];
    let totals: Vec<u32> = counters.iter().map(|counter| counter.total()).collect();
    println!("totals = {totals:?}");

    let mut borrowed = Steps {
        label: "borrowed upcast".to_string(),
        count: 4,
    };
    let counter: &mut dyn Counter = &mut borrowed;
    let debug: &mut dyn fmt::Debug = counter;
    println!("mutable debug = {debug:?}");

    let counter: Box<dyn Counter> = Box::new(Steps {
        label: "upcast".to_string(),
        count: 3,
    });
    let debug: Box<dyn fmt::Debug> = counter;
    println!("boxed debug = {debug:?}");
}

#[derive(Debug)]
pub struct Rejected(pub i32);

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "rejected {}", self.0)
    }
}

impl Error for Rejected {}

trait FunctionDescription {
    fn description(&self) -> &'static str;
}

impl FunctionDescription for fn() -> i32 {
    fn description(&self) -> &'static str {
        "function"
    }
}

fn answer() -> i32 {
    42
}

fn boxed_function() {
    let function: fn() -> i32 = answer;
    let described: Box<dyn FunctionDescription> = Box::new(function);
    println!("{} {}", described.description(), answer());
}

fn check(value: i32) -> Result<i32, Box<dyn Error>> {
    if value < 0 {
        return Err(Box::new(Rejected(value)));
    }
    if value == 0 {
        return Err("zero is not allowed".into());
    }
    let parsed: i32 = format!("{value}0").parse()?;
    Ok(parsed)
}

fn boxed_errors() {
    for value in [4, 0, -3] {
        match check(value) {
            Ok(checked) => println!("check({value}) = {checked}"),
            Err(error) => println!("check({value}) failed: {error} / {error:?}"),
        }
    }
}

pub fn main() {
    upcasts();
    counted_upcasts();
    shared_trait_objects();
    boxed_drop_order();
    boxed_errors();
    boxed_function();
    transitive_formatting();
    iterator_supertrait();
}
