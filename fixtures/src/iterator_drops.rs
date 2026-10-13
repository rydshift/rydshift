use std::rc::Rc;

struct Noisy(i32);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy(range: std::ops::Range<i32>) -> Vec<Noisy> {
    range.map(Noisy).collect()
}

pub fn main() {
    println!("filter");
    let kept: Vec<Noisy> = noisy(0..5)
        .into_iter()
        .filter(|item| item.0 % 2 == 0)
        .collect();
    println!("kept {}", kept.len());
    drop(kept);

    println!("skip and take");
    let middle: Vec<Noisy> = noisy(10..16).into_iter().skip(2).take(2).collect();
    println!("middle {}", middle.len());
    drop(middle);

    println!("count");
    let counted = noisy(20..23).into_iter();
    println!("{}", counted.count());

    println!("last");
    let last = noisy(30..33).into_iter().last();
    println!("last {}", last.as_ref().map_or(-1, |item| item.0));
    drop(last);

    println!("nth");
    let third = noisy(40..45).into_iter().nth(2);
    println!("nth {}", third.as_ref().map_or(-1, |item| item.0));
    drop(third);

    println!("find");
    let found = noisy(50..55).into_iter().find(|item| item.0 == 52);
    println!("found {}", found.as_ref().map_or(-1, |item| item.0));
    drop(found);

    println!("max_by_key");
    let largest = noisy(60..64).into_iter().max_by_key(|item| item.0 % 3);
    println!("largest {}", largest.as_ref().map_or(-1, |item| item.0));
    drop(largest);

    println!("map then filter");
    let mapped: Vec<Noisy> = (0..4).map(Noisy).filter(|item| item.0 != 1).collect();
    println!("mapped {}", mapped.len());
    drop(mapped);

    println!("early exit");
    let mut iterator = noisy(70..74).into_iter().map(|item| Noisy(item.0 + 100));
    let first = iterator.next();
    println!("first {}", first.as_ref().map_or(-1, |item| item.0));
    drop(iterator);
    println!("after iterator");
    drop(first);

    println!("step_by");
    let stepped: Vec<Noisy> = noisy(80..86).into_iter().step_by(2).collect();
    println!("stepped {}", stepped.len());
    drop(stepped);

    println!("take_while");
    let prefix: Vec<Noisy> = noisy(90..95)
        .into_iter()
        .take_while(|item| item.0 < 92)
        .collect();
    println!("prefix {}", prefix.len());
    drop(prefix);

    println!("shared");
    let shared = Rc::new(5);
    let clones: Vec<Rc<i32>> = (0..3).map(|_| Rc::clone(&shared)).collect();
    println!("count {}", Rc::strong_count(&shared));
    let odd = clones.into_iter().skip(1).count();
    println!("skipped {} count {}", odd, Rc::strong_count(&shared));
    println!("upgrade {}", Rc::downgrade(&shared).upgrade().is_some());
    println!("count {}", Rc::strong_count(&shared));
    println!("end");
}
