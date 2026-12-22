//! An error of the host's that the island is handed, which it formats, asks for its source, its
//! description and its cause, and lets go of through functions the host gives the island.

use crate::__rydshift_extern_core::mem::ManuallyDrop;
use crate::__rydshift_extern_std::collections::BTreeSet;
use crate::__rydshift_extern_std::error::Error;
use crate::__rydshift_extern_std::fmt::{self, Debug, Display, Formatter};
use crate::__rydshift_extern_std::sync::{Mutex, OnceLock, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, convert::TryFrom, string::String, vec, vec::Vec};

use super::super::Encode;
use super::super::format::Spec;
use super::super::homes;

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rydshift")]
unsafe extern "C" {
    #[link_name = "error_description"]
    fn host_description(handle: u64) -> i64;
    #[link_name = "error_cause"]
    fn host_cause(handle: u64) -> u64;
    #[link_name = "error_format"]
    fn host_format(handle: u64, debug: u32, spec: *const u8, length: usize) -> i64;
    #[link_name = "error_text"]
    fn host_text(into: *mut u8);
    #[link_name = "error_source"]
    fn host_source(handle: u64) -> u64;
    #[link_name = "error_release"]
    fn host_release(handle: u64, owned: u32);
}

#[cfg(not(target_family = "wasm"))]
unsafe extern "C" {
    #[link_name = "rydshift_error_description"]
    fn host_description(handle: u64) -> i64;
    #[link_name = "rydshift_error_cause"]
    fn host_cause(handle: u64) -> u64;
    #[link_name = "rydshift_error_format"]
    fn host_format(handle: u64, debug: u32, spec: *const u8, length: usize) -> i64;
    #[link_name = "rydshift_error_text"]
    fn host_text(into: *mut u8);
    #[link_name = "rydshift_error_source"]
    fn host_source(handle: u64) -> u64;
    #[link_name = "rydshift_error_release"]
    fn host_release(handle: u64, owned: u32);
}

/// The handles of errors the island was lent and owns now, as the copy of a cell that holds one
/// does once the program's last borrow of it ends (`cells/adopted.rs`).
static ADOPTED: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());

/// Makes the island the owner of the host's error at `handle`, which it was lent.
pub fn adopt(handle: u64) {
    ADOPTED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(handle);
}

/// An error of the host's, held by the handle the host gave it: the payload of an `io::Error`
/// the island was handed, or the source of another. The island lets go of it as it drops it,
/// saying whether it owned it, which the host then drops.
pub struct HostError {
    handle: u64,
    owned: bool,
    source: OnceLock<Option<Box<HostError>>>,
    description: OnceLock<String>,
    cause: OnceLock<Option<Box<HostError>>>,
}

impl HostError {
    /// The host's error at `handle`, which the island was given.
    pub fn new(handle: u64) -> Self {
        HostError {
            handle,
            owned: true,
            source: OnceLock::new(),
            description: OnceLock::new(),
            cause: OnceLock::new(),
        }
    }

    /// The host's error at `handle`, which the island is lent: a source, or the payload of an
    /// error lent for a call.
    pub fn lent(handle: u64) -> Self {
        HostError {
            handle,
            owned: false,
            source: OnceLock::new(),
            description: OnceLock::new(),
            cause: OnceLock::new(),
        }
    }

    /// The handle, which the host is given back with the error it owns: the island lets go of
    /// the source it found, which is its own, and not of the error. One it is lent stays.
    pub fn into_handle(self) -> Result<u64, HostError> {
        if !self.owns() {
            return Err(self);
        }
        let mut held = ManuallyDrop::new(self);
        drop(held.source.take());
        drop(held.cause.take());
        drop(held.description.take());
        Ok(held.handle)
    }

    /// Whether the island owns the error: given it, or lent it and adopted it since, which it
    /// is told once, as it gives it back or lets go of it.
    fn owns(&self) -> bool {
        self.owned
            || ADOPTED
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&self.handle)
    }

    /// The handle, which the host reads the error by without taking it back.
    pub fn handle(&self) -> u64 {
        self.handle
    }

    /// Writes the error as the host formats it, with `Debug` or `Display`, by `formatter`'s
    /// options, where `formatter` writes.
    fn written(&self, debug: bool, formatter: &mut Formatter<'_>) -> fmt::Result {
        let mut spec = Vec::new();
        if Spec::of(formatter).encode(&mut spec).is_err() {
            return Err(fmt::Error);
        }
        let length = {
            let _out = homes::Out::begin();
            // SAFETY: the host formats the error it gave this handle for and keeps the text until
            // it is asked for it, which follows at once into room for as many bytes as it says.
            unsafe { host_format(self.handle, u32::from(debug), spec.as_ptr(), spec.len()) }
        };
        let Ok(length) = usize::try_from(length) else {
            return Err(fmt::Error);
        };
        let mut text = vec![0_u8; length];
        // SAFETY: `text` has room for the `length` bytes the host writes.
        unsafe { host_text(text.as_mut_ptr()) };
        // The host's text is its own `String`, which is UTF-8.
        let text = String::from_utf8(text).map_err(|_| fmt::Error)?;
        formatter.write_str(&text)
    }

    /// The text of the error's `description` as the host gives it. A host that failed to give
    /// one has a panic of the program's to raise as the island's call returns, and the text it
    /// left meanwhile is empty.
    fn described(&self) -> String {
        let length = {
            let _out = homes::Out::begin();
            // SAFETY: the host keeps the text of the description of the error it gave this handle
            // for until it is asked for it, which follows at once into room for as many bytes.
            unsafe { host_description(self.handle) }
        };
        let Ok(length) = usize::try_from(length) else {
            return String::new();
        };
        let mut text = vec![0_u8; length];
        // SAFETY: `text` has room for the `length` bytes the host writes.
        unsafe { host_text(text.as_mut_ptr()) };
        // The host's text is its own `String`, which is UTF-8, and so is read whole.
        String::from_utf8_lossy(&text).into_owned()
    }
}

impl Drop for HostError {
    fn drop(&mut self) {
        let _out = homes::Out::begin();
        // SAFETY: the handle is the host's, and the island holds it no longer.
        unsafe { host_release(self.handle, u32::from(self.owns())) };
    }
}

impl Debug for HostError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.written(true, formatter)
    }
}

impl Display for HostError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.written(false, formatter)
    }
}

impl Error for HostError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .get_or_init(|| {
                let _out = homes::Out::begin();
                // SAFETY: the host answers the handle of the source of the error it gave this
                // handle for, or 0 where it has none.
                let source = unsafe { host_source(self.handle) };
                (source != 0).then(|| Box::new(HostError::lent(source)))
            })
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }

    fn description(&self) -> &str {
        self.description.get_or_init(|| self.described())
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.cause
            .get_or_init(|| {
                let _out = homes::Out::begin();
                // SAFETY: the host answers the handle of the cause of the error it gave this
                // handle for, which it lends, or 0 where it has none.
                let cause = unsafe { host_cause(self.handle) };
                (cause != 0).then(|| Box::new(HostError::lent(cause)))
            })
            .as_deref()
            .map(|cause| cause as &dyn Error)
    }
}
