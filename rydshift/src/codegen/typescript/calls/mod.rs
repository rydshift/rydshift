//! Standard-library call generation by family.

mod accumulation;
mod any;
mod cells;
pub(super) mod collection_methods;
pub(in crate::codegen::typescript) mod collections;
mod errors;
mod flatten;
mod hashers;
pub(in crate::codegen::typescript) mod instantiate;
mod into_iterator;
mod iterator_arguments;
mod iterator_functions;
mod iterator_records;
mod iterators;
mod memory;
mod numeric;
pub(super) mod option_result;
mod owning;
mod places;
mod range_bounds;
pub(in crate::codegen::typescript) mod records;
mod slices;
mod std_traits;
mod string;
mod traits;
pub(in crate::codegen::typescript) mod vec;
mod views;
