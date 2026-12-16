pub fn sorted<Key: FnMut(&u8) -> u8>(values: &[u8], key: Key) -> bool {
    values.iter().is_sorted_by_key(key)
}
