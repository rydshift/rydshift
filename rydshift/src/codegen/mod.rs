mod javascript;
pub mod shared;
mod typescript;

pub use javascript::JsCodegen;
pub use shared::{
    CustomMethod, ErrorTag, InternalVar, JsGlobal, JsMethod, JsProperty, MathMethod,
    PassthroughMethod, RenamedMethod, ShimTracker, ShimType, TimeMethod,
};
pub use typescript::TsCodegen;
