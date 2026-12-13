//! Mutable references generic code makes, given and lent inside what holds them: iterators,
//! trait objects, vectors, results, tuples, boxes, arrays, closures' parameters, an iterator of
//! the program's and an associated type.

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    count: i32,
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn items<Value>(list: &mut Vec<Value>) -> std::slice::IterMut<'_, Value> {
    list.iter_mut()
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn opaque<Value>(list: &mut Vec<Value>) -> impl Iterator<Item = &mut Value> {
    list.iter_mut().rev()
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn boxed<Value>(list: &mut Vec<Value>) -> Box<dyn Iterator<Item = &mut Value> + '_> {
    Box::new(list.iter_mut())
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn gathered<Value>(list: &mut Vec<Value>) -> Vec<&mut Value> {
    list.iter_mut().collect()
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn tried<Value>(list: &mut Vec<Value>) -> Result<&mut Value, String> {
    list.first_mut().ok_or_else(|| "none".to_string())
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn failed<Value>(list: &mut Vec<Value>) -> Result<i32, &mut Value> {
    match list.first_mut() {
        Some(first) => Err(first),
        None => Ok(1),
    }
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn paired<Value>(list: &mut Vec<Value>) -> Option<(&mut Value, usize)> {
    list.first_mut().map(|first| (first, 3))
}
#[expect(clippy::redundant_allocation, reason = "a borrow held in a box")]
fn held<Value>(value: &mut Value) -> Box<&mut Value> {
    Box::new(value)
}
fn array<Value>(value: &mut (Value, Value)) -> [&mut Value; 2] {
    let (first, second) = value;
    [first, second]
}
fn each<Value>(list: &mut [Value], mut change: impl FnMut(&mut Value)) {
    for value in list {
        change(value);
    }
}
fn each_pair<Value>(list: &mut [Value], mut change: impl FnMut((usize, &mut Value))) {
    for pair in list.iter_mut().enumerate() {
        change(pair);
    }
}
fn each_option<Value>(list: &mut [Value], change: &mut dyn FnMut(Option<&mut Value>)) {
    change(list.first_mut());
    change(None);
}
struct Walk<'a, Value> {
    rest: std::slice::IterMut<'a, Value>,
}
impl<'a, Value> Iterator for Walk<'a, Value> {
    type Item = &'a mut Value;
    fn next(&mut self) -> Option<&'a mut Value> {
        self.rest.next()
    }
}
#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn walk<Value>(list: &mut Vec<Value>) -> Walk<'_, Value> {
    Walk {
        rest: list.iter_mut(),
    }
}
trait Lend {
    type Held;
    fn lend(&mut self) -> &mut Self::Held;
    fn lend_option(&mut self) -> Option<&mut Self::Held>;
}
struct Keeper<Value> {
    kept: Value,
}
impl<Value> Lend for Keeper<Value> {
    type Held = Value;
    fn lend(&mut self) -> &mut Value {
        &mut self.kept
    }
    fn lend_option(&mut self) -> Option<&mut Value> {
        Some(&mut self.kept)
    }
}

pub fn main() {
    let mut list = vec![Counter { count: 1 }, Counter { count: 2 }];
    for item in items(&mut list) {
        item.count += 10;
        *item = Counter {
            count: item.count * 2,
        };
    }
    for item in opaque(&mut list) {
        item.count += 1;
    }
    for item in boxed(&mut list) {
        item.count += 1;
    }
    for item in gathered(&mut list) {
        item.count += 1;
    }
    if let Ok(first) = tried(&mut list) {
        first.count = 5;
    }
    if let Err(first) = failed(&mut list) {
        first.count += 5;
    }
    if let Some((first, by)) = paired(&mut list) {
        first.count += by as i32;
    }
    held(&mut list[1]).count += 7;
    each(&mut list, |item| item.count *= 2);
    each_pair(&mut list, |(index, item)| item.count += index as i32);
    each_option(&mut list, &mut |item| {
        if let Some(item) = item {
            item.count += 100;
        }
    });
    for item in walk(&mut list) {
        item.count += 1000;
    }
    if let Some(item) = walk(&mut list).next() {
        item.count += 1;
    }
    println!("{list:?}");
    let mut pair = (Counter { count: 0 }, Counter { count: 0 });
    let [first, second] = array(&mut pair);
    first.count = 1;
    second.count = 2;
    println!("{pair:?}");
    let mut keeper = Keeper {
        kept: Counter { count: 3 },
    };
    keeper.lend().count += 1;
    if let Some(kept) = keeper.lend_option() {
        kept.count *= 10;
        *kept = Counter {
            count: kept.count + 1,
        };
    }
    println!("{:?}", keeper.kept);

    let mut list = vec![1, 2];
    for item in items(&mut list) {
        *item += 10;
    }
    for item in opaque(&mut list) {
        *item += 1;
    }
    for item in boxed(&mut list) {
        *item += 1;
    }
    for item in gathered(&mut list) {
        *item += 1;
    }
    if let Ok(first) = tried(&mut list) {
        *first = 5;
    }
    if let Err(first) = failed(&mut list) {
        *first += 5;
    }
    if let Some((first, by)) = paired(&mut list) {
        *first += by as i32;
    }
    **held(&mut list[1]) += 7;
    each(&mut list, |item| *item *= 2);
    each_pair(&mut list, |(index, item)| *item += index as i32);
    for item in walk(&mut list) {
        *item += 1000;
    }
    println!("{list:?}");
    let mut keeper = Keeper { kept: 3 };
    *keeper.lend() += 1;
    if let Some(kept) = keeper.lend_option() {
        *kept *= 10;
    }
    println!("{:?}", keeper.kept);
}
