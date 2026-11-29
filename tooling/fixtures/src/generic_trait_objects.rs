//! Trait objects of a trait generic over types: `dyn Convert<u64>` and `dyn Convert<u8>` are
//! objects of different vtables, a type argument that owns what it holds is dropped by the
//! object's impl, and an object of a trait with both a type parameter and an associated type
//! is handed to generic code as the impl of its trait.

trait Convert<T> {
    fn convert(&self) -> T;

    fn name(&self) -> String {
        String::from("convert")
    }

    fn pair(&self) -> (T, T) {
        (self.convert(), self.convert())
    }
}

trait Keyed<K> {
    type Value;

    fn get(&self, key: K) -> Self::Value;
}

struct Seven;

impl Convert<u64> for Seven {
    fn convert(&self) -> u64 {
        7
    }
}

impl Convert<u8> for Seven {
    fn convert(&self) -> u8 {
        8
    }

    fn name(&self) -> String {
        String::from("byte")
    }
}

struct Label(&'static str);

impl Convert<String> for Label {
    fn convert(&self) -> String {
        format!("<{}>", self.0)
    }
}

struct Table {
    offset: u32,
}

impl Keyed<u32> for Table {
    type Value = String;

    fn get(&self, key: u32) -> String {
        format!("row {}", key + self.offset)
    }
}

fn wide(value: &dyn Convert<u64>) -> u64 {
    value.convert()
}

fn narrow(value: Box<dyn Convert<u8>>) -> u8 {
    value.convert()
}

fn through<C: Convert<u64> + ?Sized>(value: &C) -> u64 {
    value.convert() + 1
}

fn lookup<K: Copy, T: Keyed<K> + ?Sized>(table: &T, key: K) -> T::Value {
    table.get(key)
}

pub fn main() {
    let seven = Seven;
    println!("{}", wide(&seven));
    println!("{}", narrow(Box::new(Seven)));
    let objects: Vec<Box<dyn Convert<u64>>> = vec![Box::new(Seven), Box::new(Seven)];
    for item in &objects {
        println!("{} {} {:?}", item.name(), item.convert(), item.pair());
    }
    let narrow_ref: &dyn Convert<u8> = &seven;
    println!(
        "{} {} {:?}",
        narrow_ref.name(),
        narrow_ref.convert(),
        narrow_ref.pair()
    );
    println!("{}", through(objects[0].as_ref()));
    let labels: Vec<Box<dyn Convert<String>>> = vec![Box::new(Label("a")), Box::new(Label("b"))];
    for label in &labels {
        let (first, second) = label.pair();
        println!("{} {first} {second}", label.convert());
    }
    let table: Box<dyn Keyed<u32, Value = String>> = Box::new(Table { offset: 10 });
    println!("{}", table.get(1));
    println!("{}", lookup(table.as_ref(), 5));
}
