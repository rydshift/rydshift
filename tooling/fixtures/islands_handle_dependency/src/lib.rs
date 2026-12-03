//! A dependency that owns a type whose raw pointer makes every value stay in an island.

pub struct IslandValue {
    pointer: *const u8,
    label: String,
}

impl IslandValue {
    pub fn new(label: &str) -> Self {
        println!("creating {label}");
        Self {
            pointer: std::ptr::null(),
            label: label.to_owned(),
        }
    }

    pub fn label(&self) -> &str {
        debug_assert!(self.pointer.is_null());
        &self.label
    }

    pub fn rename(&mut self, label: &str) {
        println!("renaming {} to {label}", self.label);
        self.label = label.to_owned();
    }
}

/// A value whose fields are public, and whose raw pointer keeps it in the island: the crates
/// that link it read, build and match its fields in their own code set aside for the island.
pub struct Marked {
    pub pointer: *const u8,
    pub label: String,
    pub count: u32,
}

impl Drop for IslandValue {
    fn drop(&mut self) {
        println!("dropping {}", self.label);
    }
}
