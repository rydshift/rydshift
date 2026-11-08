use std::cell::RefCell;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::iter;
use std::pin::Pin;

#[derive(Clone, Debug)]
struct Label(String);

#[derive(Copy, Debug)]
struct CloneCounter(u8);

#[expect(
    clippy::non_canonical_clone_impl,
    reason = "the fixture distinguishes clone_from witness dispatch from clone"
)]
impl Clone for CloneCounter {
    fn clone(&self) -> Self {
        *self
    }

    fn clone_from(&mut self, source: &Self) {
        self.0 = source.0.wrapping_add(1);
    }
}

fn clone_into<T: Copy + Clone>(target: &mut T, source: &T) {
    target.clone_from(source);
}

fn integer_from_char<T: TryFrom<char>>(value: char) -> Result<T, T::Error> {
    T::try_from(value)
}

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
    let mut counted = CloneCounter(1);
    clone_into(&mut counted, &CloneCounter(2));
    println!("{counted:?}");
    let mut deque = VecDeque::with_capacity(16);
    deque.extend([1, 2, 3]);
    deque.clone_from(&VecDeque::from([7, 8]));
    println!("{} {deque:?}", deque.capacity());
    let mut heap = BinaryHeap::with_capacity(16);
    heap.extend([1, 2, 3]);
    heap.clone_from(&BinaryHeap::from([7, 8]));
    println!("{} {:?}", heap.capacity(), heap.into_sorted_vec());
    let mut cell = RefCell::new(CloneCounter(1));
    cell.clone_from(&RefCell::new(CloneCounter(4)));
    println!("{:?}", cell.into_inner());
    let mut pinned_value = 5;
    let mut pinned = Pin::new(&mut pinned_value);
    *pinned += 1;
    *pinned.as_mut().get_mut() += 1;
    println!("{}", *pinned);
    println!("{:?}", u8::try_from('ÿ').ok());
    println!("{}", u8::try_from('Ā').is_err());
    let short: Result<u16, _> = integer_from_char('⚧');
    let large_short: Result<u16, _> = integer_from_char('🥷');
    println!("{:?} {}", short.ok(), large_short.is_err());
}
