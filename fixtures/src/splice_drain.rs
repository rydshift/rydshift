pub fn main() {
    let mut numbers = vec![1, 2, 3, 4, 5];
    numbers.splice(1..3, [7, 8, 9]);
    println!("discarded = {numbers:?}");
    let removed: Vec<i32> = numbers.splice(..2, [0]).collect();
    println!("collected = {removed:?} {numbers:?}");
    let mut words = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let first = words.splice(1.., ["x".to_string(), "y".to_string()]).next();
    println!("partial = {first:?} {words:?}");
    let drained: Vec<i32> = numbers.drain(1..3).collect();
    numbers.drain(..1);
    println!("drain = {drained:?} {numbers:?}");
    numbers.truncate(1);
    numbers.clear();
    println!("cleared = {numbers:?}");
}
