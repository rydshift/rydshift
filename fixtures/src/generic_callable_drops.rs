pub struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder<Call: FnOnce()>(Call);

impl<Call: FnOnce()> Holder<Call> {
    fn run(self) {
        (self.0)();
    }

    fn ignore(self) {
        println!("ignored holder");
    }
}

struct DroppingHolder<Call: FnOnce()>(Option<Call>);

impl<Call: FnOnce()> Drop for DroppingHolder<Call> {
    fn drop(&mut self) {
        println!("dropping holder");
        if let Some(call) = self.0.take() {
            call();
        }
    }
}

pub fn main() {
    let loud = Loud("normal");
    Holder(move || drop(loud)).run();
    let ignored = Loud("ignored");
    Holder(move || drop(ignored)).ignore();
    let dropped = Loud("destructor");
    drop(DroppingHolder(Some(move || drop(dropped))));
    println!("ran");
}

pub fn panic_case_generic_callable_drop() {
    let loud = Loud("panic");
    Holder(move || {
        let _held = loud;
        panic!("generic callable panic");
    })
    .run();
}

pub fn panic_case_generic_callable_holder_drop() {
    let loud = Loud("holder panic");
    let _holder = Holder(move || drop(loud));
    panic!("generic holder panic");
}

pub fn panic_case_generic_callable_destructor() {
    let loud = Loud("destructor panic");
    let _holder = DroppingHolder(Some(move || drop(loud)));
    panic!("generic destructor panic");
}
