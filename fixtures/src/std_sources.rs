use std::collections::{BTreeMap, HashMap};
use std::iter;
use std::pin::Pin;

#[derive(Clone, Debug)]
struct Label(String);

pub fn main() {
    let once: Vec<i32> = iter::once(1)
        .chain(iter::empty())
        .chain(iter::once(2))
        .collect();
    println!("{once:?}");
    let mut count = 0;
    let generated: Vec<i32> = iter::from_fn(|| {
        count += 1;
        (count < 4).then_some(count * count)
    })
    .collect();
    println!("{generated:?}");
    let powers: Vec<u32> = iter::successors(Some(1u32), |value| value.checked_mul(10))
        .take(5)
        .collect();
    println!("{powers:?}");
    let cycled: Vec<char> = "ab".chars().cycle().take(5).collect();
    println!("{cycled:?}");
    let repeated: Vec<&str> = iter::repeat("x").skip(1).take(3).collect();
    println!("{repeated:?}");
    let mut peekable = [1, 2, 3, 10, 11].into_iter().peekable();
    let mut small = Vec::new();
    while let Some(value) = peekable.next_if(|value| *value < 5) {
        small.push(value);
    }
    println!(
        "{small:?} {:?} {:?}",
        peekable.next_if_eq(&10),
        peekable.next_if_eq(&99)
    );
    let stopped = [1, 2, 3, 4]
        .iter()
        .try_for_each(|value| if *value < 3 { Ok(()) } else { Err(*value) });
    println!("{stopped:?}");
    let folded = [1, 2, 3]
        .iter()
        .try_fold(0i32, |sum, value| sum.checked_add(*value));
    println!("{folded:?}");
    println!("{}", [3, 1].iter().is_sorted());
    let mut scores: HashMap<String, usize> = HashMap::new();
    let length = *scores
        .entry("alpha".to_string())
        .or_insert_with_key(|key| key.len());
    println!("{length}");
    let mut ordered: BTreeMap<&str, i32> = BTreeMap::new();
    println!(
        "{}",
        ordered
            .entry("b")
            .or_insert_with_key(|key| key.len() as i32)
    );
    println!("{}", std::convert::identity(5));
    let borrowed: Result<&i32, String> = Ok(&4);
    println!("{:?}", borrowed.copied());
    let mut label = Label("first".to_string());
    label.clone_from(&Label("second".to_string()));
    let mut number = 3;
    number.clone_from(&8);
    println!("{label:?} {} {number}", label.0.len());
    let mut pinned_value = 5;
    let mut pinned = Pin::new(&mut pinned_value);
    *pinned += 1;
    *pinned.as_mut().get_mut() += 1;
    println!("{}", *pinned);
}
