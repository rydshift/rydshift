//! Standard-library call generation by family.

mod cells;
pub(super) mod collection_methods;
mod collections;
mod flatten;
pub(in crate::codegen::typescript) mod instantiate;
mod into_iterator;
mod iterator_arguments;
mod iterator_functions;
mod iterator_records;
mod iterators;
mod memory;
mod numeric;
pub(super) mod option_result;
pub(in crate::codegen::typescript) mod records;
mod slices;
mod std_traits;
mod string;
mod traits;
pub(in crate::codegen::typescript) mod vec;
pub(in crate::codegen::typescript) mod web;
