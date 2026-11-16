//! The vanilla playground: data and logic in Rust, and the page that shows them, built and
//! driven from Rust through `rydshift::web`.

mod browser;
mod cards;
pub mod counting;
pub mod crossing;
pub mod ledger;
mod page;
mod signup;
pub mod threads;

use page::Page;

/// Wires every control of the page. Without a browser there is no page, and nothing to do.
pub fn start() {
    let Some(page) = Page::find() else {
        return;
    };
    if let Err(error) = cards::wire(&page)
        .and_then(|()| browser::wire(&page))
        .and_then(|()| counting::wire(&page))
        .and_then(|()| ledger::wire(&page))
        .and_then(|()| crossing::wire(&page))
        .and_then(|()| signup::wire(&page))
        .and_then(|()| threads::wire(&page))
    {
        rydshift::web::console::error(page.scope(), &error.to_string());
    }
}

/// What `/api/test` answers. The page's own script calls it, and gets a promise.
pub async fn api_message() -> String {
    answered().await
}

async fn answered() -> String {
    let Some(scope) = rydshift::web::global() else {
        return "no browser".to_string();
    };
    match rydshift::web::net::get_text(&scope, "/api/test").await {
        Ok(text) => text,
        Err(error) => format!("Fetch failed: {error}"),
    }
}

/// A simple user struct
#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub active: bool,
}

impl User {
    pub fn new(id: u32, name: String, email: String) -> Self {
        Self {
            id,
            name,
            email,
            active: true,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    pub fn display_name(&self) -> String {
        format!("{} ({})", self.name, self.email)
    }
}

/// Status enum for operations
#[derive(Debug)]
pub enum Status {
    Success,
    Pending,
    Failed(String),
}

/// Simple counter for testing state
#[derive(Debug, Default)]
pub struct Counter {
    value: i32,
}

impl Counter {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn with_value(value: i32) -> Self {
        Self { value }
    }

    pub fn get(&self) -> i32 {
        self.value
    }

    /// The value, beside what `/api/test` answers. A script that calls it gets a promise.
    pub async fn reported(&self) -> String {
        format!("{} with {}", self.value, answered().await)
    }

    pub fn increment(&mut self) {
        self.value += 1;
    }

    pub fn decrement(&mut self) {
        self.value -= 1;
    }

    pub fn add(&mut self, n: i32) {
        self.value += n;
    }

    pub fn reset(&mut self) {
        self.value = 0;
    }
}

// ============================================================================
// Utility Functions
// ============================================================================

/// Simple math utilities
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

pub fn factorial(n: u32) -> u32 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}

/// `n!`, or `None` where it does not fit a `u32`.
pub fn checked_factorial(n: u32) -> Option<u32> {
    (1..=n).try_fold(1_u32, |product, factor| product.checked_mul(factor))
}

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

/// String utilities
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// ============================================================================
// Island: memory as bytes, which TypeScript has no form for. With `islands = true`
// in rydshift.toml these are compiled to WebAssembly and called from the page.
// ============================================================================

/// The FNV-1a hash of a text's bytes, read one at a time through a raw pointer.
pub fn checksum(text: &str) -> u32 {
    let bytes = text.as_bytes();
    let start = bytes.as_ptr();
    let mut hash: u32 = 2_166_136_261;
    for offset in 0..bytes.len() {
        // SAFETY: `offset` is less than the length of the slice `start` points to.
        let byte = unsafe { *start.add(offset) };
        hash = (hash ^ u32::from(byte)).wrapping_mul(16_777_619);
    }
    hash
}

/// The byte of a text at `index`. Panics for an index past the end.
pub fn byte_at(text: &str, index: u32) -> u8 {
    let bytes = text.as_bytes();
    assert!(
        (index as usize) < bytes.len(),
        "index {index} is past the end of {} bytes",
        bytes.len()
    );
    // SAFETY: the index was checked against the length just above.
    unsafe { *bytes.as_ptr().add(index as usize) }
}

/// How often each byte value of a text occurs, most frequent first, and prints the count.
pub fn byte_counts(text: &str) -> Vec<(u8, u32)> {
    let mut counts = [0_u32; 256];
    let bytes = text.as_bytes();
    let start = bytes.as_ptr();
    for offset in 0..bytes.len() {
        // SAFETY: `offset` is less than the length of the slice `start` points to.
        counts[usize::from(unsafe { *start.add(offset) })] += 1;
    }
    let mut found: Vec<(u8, u32)> = (0_u8..=255)
        .zip(counts)
        .filter(|(_, count)| *count > 0)
        .collect();
    found.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    println!("island counted {} distinct bytes", found.len());
    found
}
