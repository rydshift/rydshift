struct Noisy(i32);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn total(values: &Vec<i32>) -> i32 {
    let mut iterator = IntoIterator::into_iter(values);
    let first = iterator.next();
    let mut sum = first.copied().unwrap_or(0);
    for value in iterator {
        sum += *value;
    }
    sum
}

fn bump(values: &mut Vec<i32>) {
    for value in IntoIterator::into_iter(values) {
        *value += 1;
    }
}

pub fn main() {
    let mut values = vec![1, 2, 3];
    println!("{}", total(&values));
    bump(&mut values);
    println!("{:?}", values);
    let mut noisy = vec![Noisy(1), Noisy(2), Noisy(3), Noisy(4)];
    noisy.retain(|item| item.0 != 2);
    println!("retained {}", noisy.len());
    noisy.truncate(2);
    println!("truncated {}", noisy.len());
    let mut drained = noisy.drain(..1);
    println!("draining");
    let first = drained.next();
    drop(drained);
    println!("first {}", first.map_or(0, |item| item.0));
    noisy.clear();
    println!("cleared");
    let more = vec![Noisy(10), Noisy(11), Noisy(12)];
    let mut iterator = more.into_iter();
    let head = iterator.next();
    println!("head {}", head.as_ref().map_or(0, |item| item.0));
    drop(iterator);
    println!("end");
}
