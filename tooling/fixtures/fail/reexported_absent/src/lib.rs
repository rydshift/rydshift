// A crate that re-exports an item of its dependency that cannot be translated: named, it is
// rejected, and a module or a glob that holds it gives what of it can be.

pub use used::pointed as renamed; //~ ERROR rydshift: `used::pointed`, which is re-exported here, cannot be translated
pub use used::held;
pub use used::held::*;
