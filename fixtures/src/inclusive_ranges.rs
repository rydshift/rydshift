//! A range that includes its end reaches the type's last value without going past it.

pub fn main() {
    println!("{}", (250_u8..=255).count());
    let all: Vec<u8> = (253..=u8::MAX).collect();
    println!("{all:?}");
    let backwards: Vec<i8> = (i8::MIN..=-126).rev().collect();
    println!("{backwards:?}");
    println!("{:?}", (0..=10).step_by(4).collect::<Vec<_>>());
    let (low, high) = (5, 4);
    println!("{} {}", (low..=high).is_empty(), (low..=low).is_empty());
    println!("{} {}", (1..=10).contains(&10), (1..10).contains(&10));
    let wide: i64 = (i32::MAX - 2..=i32::MAX).map(i64::from).sum();
    println!("{wide}");
    let mut range = 1..=3;
    println!(
        "{:?} {:?} {:?} {:?} {:?}",
        range.next(),
        range.next_back(),
        range.next(),
        range.next(),
        range
    );
    println!("{:?}", (u64::MAX - 1..=u64::MAX).collect::<Vec<_>>());
    println!("{:?}", ('x'..='z').collect::<String>());
}
