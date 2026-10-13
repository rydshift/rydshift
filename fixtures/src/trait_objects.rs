use std::cell::RefCell;
use std::error::Error;
use std::fmt;
use std::rc::Rc;

pub trait Named {
    fn name(&self) -> String;
}

pub trait Greeter: Named + fmt::Display {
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

fn upcasts() {
    let greeter: Box<dyn Greeter> = Box::new(Person("ann".to_string()));
    println!("{} {} {}", greeter.greet(), show(&*greeter), greeter);
    let named: Box<dyn Named> = greeter;
    println!("upcast box = {}", named.name());
}

pub trait Counter: fmt::Debug {
    fn bump(&mut self) -> u32;
    fn total(&self) -> u32;
}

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
}

#[derive(Debug)]
pub struct Rejected(pub i32);

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "rejected {}", self.0)
    }
}

impl Error for Rejected {}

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
    shared_trait_objects();
    boxed_drop_order();
    boxed_errors();
}
