/// Sorts pairs of a key and a callback by their keys. It is handed the layout of the pairs,
/// which hold a trait object.
pub fn by_key<T: Ord>(mut items: Vec<(T, Box<dyn Fn() -> u8>)>) -> Vec<(T, Box<dyn Fn() -> u8>)> {
    items.sort_by(|left, right| left.0.cmp(&right.0));
    items
}
