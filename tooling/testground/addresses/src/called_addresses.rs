//! The addresses of references handed to closures, function values and generic functions: each is
//! where its caller says it is, whoever calls the closure and however often it is handed on.

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn address<T>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

fn applied(called: impl Fn(&u32) -> usize, value: &u32) -> usize {
    called(value)
}

fn applied_to<T>(called: impl Fn(&T) -> usize, value: &T) -> usize {
    called(value)
}

fn handed_on(called: impl Fn(&u32) -> usize, value: &u32) -> usize {
    applied(called, value)
}

fn first_of<'items>(mut items: impl Iterator<Item = &'items u32>) -> usize {
    items.next().map_or(0, address)
}

fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn last<T>(items: &[T]) -> usize {
    items.last().map_or(0, address)
}

fn at<T>(items: &[T], index: usize) -> usize {
    address(&items[index])
}

fn each<T>(items: &[T]) -> Vec<usize> {
    let mut found = Vec::new();
    for item in items {
        found.push(address(item) - address(&items[0]));
    }
    found
}

/// What is asked of a value by the trait's implementor, which reads its address or does not.
trait Asked {
    fn ask(&self, called: impl Fn(&u32) -> u32) -> u32;
}

impl Asked for [u32] {
    fn ask(&self, called: impl Fn(&u32) -> u32) -> u32 {
        self.iter().map(called).sum()
    }
}

fn closures(ends: &[u32; 3]) {
    let start = address(ends);
    println!("applied {}", applied(|end| address(end), &ends[1]) - start);
    println!(
        "generic {}",
        applied_to(|end| address(end), &ends[2]) - start
    );
    println!("handed {}", handed_on(|end| address(end), &ends[1]) - start);
    let held = |end: &u32| address(end) - start;
    println!("held {} {}", held(&ends[0]), held(&ends[2]));
    let boxed: Box<dyn Fn(&u32) -> usize> = Box::new(|end| address(end));
    println!("boxed {}", boxed(&ends[1]) - start);
    let named: fn(&u32) -> usize = address;
    println!("named {}", named(&ends[2]) - start);
    let pairs = [(1u32, 2u32), (3, 4)];
    let found: Vec<usize> = pairs
        .iter()
        .map(|(_, second)| address(second) - address(&pairs))
        .collect();
    println!("pairs {found:?}");
    let odd = |end: &u32| end % 2 == 1;
    println!(
        "odd {}",
        ends.iter().copied().filter(|end| odd(end)).count()
    );
    println!("asked {}", ends.ask(|end| end * 2));
}

fn generics(ends: &[u32; 3]) {
    let start = address(ends);
    println!("first of {}", first_of(ends.iter()) - start);
    if let Some(end) = first(ends) {
        println!("first {end} {}", address(end) - start);
    }
    println!("last {}", last(ends) - start);
    println!("at {}", at(ends, 1) - start);
    println!("each {:?}", each(ends));
    let points = vec![Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    let start = address(&points[0]);
    if let Some(point) = first(&points) {
        println!(
            "point {point:?} {} {}",
            address(point) - start,
            point.x + point.y
        );
    }
    println!(
        "points {} {} {:?}",
        last(&points) - start,
        at(&points, 1) - start,
        each(&points)
    );
}

pub fn main() {
    let ends = [1u32, 2, 3];
    closures(&ends);
    generics(&ends);
}
