use std::cell::RefCell;
use std::collections::HashMap;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Noisy {
    fn value(&self) -> i32 {
        self.0.len() as i32
    }
}

fn condition_then_mutate(items: &RefCell<Vec<i32>>) {
    if items.borrow().is_empty() {
        items.borrow_mut().push(1);
    }
    while items.borrow().len() < 3 {
        let next = items.borrow().len() as i32 + 1;
        items.borrow_mut().push(next);
    }
    println!("condition = {:?}", items.borrow());
}

fn early_return(cache: &RefCell<HashMap<String, i32>>, key: &str) -> Option<i32> {
    let found = cache.borrow().get(key).copied()?;
    cache.borrow_mut().insert(format!("{key}!"), found + 1);
    Some(found)
}

fn return_inside_statement(items: &RefCell<Vec<i32>>, wanted: i32) -> bool {
    for index in 0..3 {
        if items.borrow().get(index).copied() == Some(wanted) {
            return true;
        }
    }
    items.borrow_mut().push(wanted);
    false
}

fn closure_tail(items: &RefCell<Vec<i32>>) {
    let push = |value: i32| items.borrow_mut().push(value);
    push(7);
    push(8);
    let length = || items.borrow().len();
    println!("closure = {} {:?}", length(), items.borrow());
}

fn match_arms(items: &RefCell<Vec<i32>>, pick: u8) -> i32 {
    match pick {
        0 => items.borrow().len() as i32,
        1 => items.borrow().iter().sum(),
        _ => {
            items.borrow_mut().clear();
            -1
        }
    }
}

fn drop_order() -> i32 {
    let kept = Noisy("kept");
    let total = Noisy("temporary").value() + kept.value();
    println!("after statement");
    if Noisy("condition").value() > 3 {
        println!("in branch");
    }
    let tail = Noisy("tail").value();
    println!("before return");
    total + tail + Noisy("returned").value()
}

fn break_with_temporary(items: &RefCell<Vec<i32>>) -> usize {
    let mut rounds = 0;
    loop {
        rounds += 1;
        if items.borrow().len() > 4 || rounds > 10 {
            break;
        }
        items.borrow_mut().push(rounds as i32);
    }
    rounds
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn pick(flag: bool) -> &'static str {
    match make("scrutinee") {
        Noisy(name) if flag => name,
        _ => "other",
    }
}

fn read_in_place() {
    let name = make("field").0;
    println!("read {name}");
    println!("picked {}", pick(true));
    println!("picked {}", pick(false));
    let _ = make("ignored");
    println!("after ignored");
}

pub fn main() {
    let items = RefCell::new(Vec::new());
    condition_then_mutate(&items);

    let cache = RefCell::new(HashMap::new());
    cache.borrow_mut().insert("a".to_string(), 1);
    println!(
        "early = {:?} {:?}",
        early_return(&cache, "a"),
        early_return(&cache, "zz")
    );
    println!(
        "early again = {:?} {}",
        early_return(&cache, "a!"),
        cache.borrow().len()
    );

    println!(
        "return = {} {}",
        return_inside_statement(&items, 2),
        return_inside_statement(&items, 9)
    );
    println!("items = {:?}", items.borrow());
    closure_tail(&items);
    println!(
        "arms = {} {} {}",
        match_arms(&items, 0),
        match_arms(&items, 1),
        match_arms(&items, 2)
    );
    println!("arms after = {}", match_arms(&items, 0));
    println!("order = {}", drop_order());
    println!(
        "break = {} {:?}",
        break_with_temporary(&items),
        items.borrow()
    );
    read_in_place();
}
