//! The testground's web package: a page built and driven from Rust through `rydshift::web`, run
//! in Chromium, Firefox and WebKit by its Playwright specs (`e2e/`). It holds what only a browser
//! shows: the platform's calls, workers and their messages, a form, an island and its threads
//! loaded from the page, and the float kernels bundled for it.

mod browser;
mod cards;
pub mod counting;
pub mod crossing;
pub mod ledger;
mod page;
mod signup;
pub mod threads;

use page::Page;

/// Items of a dependency's under this crate's paths, which the page's own script calls there.
pub use fixtures_dependency_base::{Counter as Tally, GREETING, checked_divide as divided};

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

/// The counter card's count, and a value whose `async` method the page's own script calls, and
/// gets a promise of.
#[derive(Debug, Default)]
pub struct Counter {
    value: i32,
}

impl Counter {
    pub fn with_value(value: i32) -> Self {
        Self { value }
    }

    pub fn get(&self) -> i32 {
        self.value
    }

    pub fn increment(&mut self) {
        self.value = self.value.wrapping_add(1);
    }

    /// The value, beside what `/api/test` answers. A script that calls it gets a promise.
    pub async fn reported(&self) -> String {
        format!("{} with {}", self.value, answered().await)
    }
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
