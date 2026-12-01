//! Supertraits of one name from different modules, whose methods may be of one name too.

mod first {
    pub trait Conv {
        fn one(&self) -> u8;
        fn shared(&self) -> u8;
    }
}

mod second {
    pub trait Conv {
        fn two(&self) -> u16;
        fn shared(&self) -> u16;
    }
}

trait Draw {
    fn name(&self) -> String;
}

trait Show: Draw + first::Conv + second::Conv {
    fn draw(&self) -> String {
        format!("[{}]", self.name())
    }
}

struct Value;

impl Draw for Value {
    fn name(&self) -> String {
        "value".to_owned()
    }
}

impl first::Conv for Value {
    fn one(&self) -> u8 {
        1
    }

    fn shared(&self) -> u8 {
        3
    }
}

impl second::Conv for Value {
    fn two(&self) -> u16 {
        2
    }

    fn shared(&self) -> u16 {
        4
    }
}

impl Show for Value {}

fn show<Given: Show + ?Sized>(given: &Given) -> String {
    format!(
        "{} {} {} {} {} {}",
        given.draw(),
        given.name(),
        given.one(),
        given.two(),
        first::Conv::shared(given),
        second::Conv::shared(given)
    )
}

pub fn main() {
    println!("{}", show(&Value));
    let object: &dyn Show = &Value;
    println!("{}", show(object));
    println!(
        "{} {} {} {}",
        object.one(),
        object.two(),
        first::Conv::shared(object),
        second::Conv::shared(object)
    );
    let upcast: &dyn second::Conv = object;
    println!("{} {}", upcast.two(), upcast.shared());
}
