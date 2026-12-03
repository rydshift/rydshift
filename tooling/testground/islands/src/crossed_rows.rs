//! Covers: fixtures_islands::island_rows.
//! Slices of values the island keeps, lent to island functions and given back by one: a slice
//! is where the island keeps the values, so what lends a row it holds runs in the island with
//! the row, and the slice crosses as where its elements are and how many. What keeps such values
//! in a row of its own, moves them and lends each alone is translated.

/// A name and how often it was seen, behind a raw pointer: its values stay in the island.
pub struct Tag {
    name: String,
    seen: *mut u32,
}

impl Tag {
    pub fn new(name: &str) -> Tag {
        Tag {
            name: name.to_owned(),
            seen: Box::into_raw(Box::new(0)),
        }
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }
}

impl Drop for Tag {
    fn drop(&mut self) {
        // SAFETY: `seen` is the box `new` made, which only this frees.
        let seen = unsafe { Box::from_raw(self.seen) };
        println!("drop {} seen {}", self.name, seen);
    }
}

/// Marks each tag seen, where the row keeps it, and gives how many it marked.
pub fn mark_all(tags: &mut [Tag]) -> usize {
    for tag in tags.iter_mut() {
        // SAFETY: as in `drop`, and only this borrow reaches the tag.
        unsafe { *tag.seen += 1 };
    }
    tags.len()
}

/// What each tag is called and how often it was seen.
pub fn described(tags: &[Tag]) -> Vec<String> {
    tags.iter()
        // SAFETY: as in `drop`.
        .map(|tag| format!("{} {}", tag.name, unsafe { *tag.seen }))
        .collect()
}

/// The tags after the first, lent back from the same row.
pub fn rest(tags: &[Tag]) -> &[Tag] {
    tags.get(1..).unwrap_or_default()
}

/// Lends the row it holds to the functions above, so it runs in the island with the row.
fn seen_twice(names: &[&str]) -> (usize, Vec<String>) {
    let mut row: Vec<Tag> = names.iter().map(|name| Tag::new(name)).collect();
    mark_all(&mut row);
    let marked = mark_all(&mut row[1..]);
    (marked, described(rest(&row)))
}

/// Keeps tags in a row of its own, moves them and lends each alone, which is translated.
fn reordered() -> Vec<String> {
    let mut row = vec![Tag::new("b"), Tag::new("a"), Tag::new("c")];
    row.reverse();
    let first = row.remove(0);
    let mut names: Vec<String> = row.iter().map(Tag::name).collect();
    names.push(first.name());
    names
}

pub fn main() {
    println!("{:?}", seen_twice(&["x", "y", "z"]));
    println!("{:?}", seen_twice(&[]));
    println!("{:?}", reordered());
}
