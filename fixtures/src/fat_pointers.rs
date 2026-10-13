use std::cell::RefCell;
use std::rc::Rc;

trait Counter {
    fn bump(&mut self) -> i32;
    fn name(&self) -> String;
}

struct Step {
    by: i32,
    total: i32,
}

impl Counter for Step {
    fn bump(&mut self) -> i32 {
        self.total += self.by;
        self.total
    }
    fn name(&self) -> String {
        format!("step {}", self.by)
    }
}

impl Drop for Step {
    fn drop(&mut self) {
        println!("drop step {} at {}", self.by, self.total);
    }
}

trait Observer {
    fn seen(&self, value: i32);
}

struct Log {
    prefix: &'static str,
}

impl Observer for Log {
    fn seen(&self, value: i32) {
        println!("{} {}", self.prefix, value);
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        println!("drop log {}", self.prefix);
    }
}

fn notify(observers: &[Rc<dyn Observer>], value: i32) {
    for observer in observers {
        observer.seen(value);
    }
}

pub fn main() {
    let concrete = Rc::new(RefCell::new(Step { by: 2, total: 0 }));
    let shared: Rc<RefCell<dyn Counter>> = concrete.clone();
    println!("{}", shared.borrow_mut().bump());
    println!("{}", shared.borrow_mut().bump());
    println!("{} {}", shared.borrow().name(), concrete.borrow().total);
    println!("count {}", Rc::strong_count(&shared));
    let again = Rc::clone(&shared);
    println!("count {}", Rc::strong_count(&concrete));
    drop(again);
    drop(concrete);
    println!("count {}", Rc::strong_count(&shared));
    drop(shared);
    println!("after counter");

    let log = Rc::new(Log { prefix: "log" });
    let mut observers: Vec<Rc<dyn Observer>> = vec![log.clone()];
    observers.push(Rc::new(Log { prefix: "second" }));
    notify(&observers, 7);
    println!("count {}", Rc::strong_count(&log));
    drop(observers);
    println!("count {}", Rc::strong_count(&log));
    println!("end");
}
