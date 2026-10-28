//! The platform's interfaces, dictionaries, enumerations and unions, and the exceptions its
//! operations throw, from webref's WebIDL: what some engine ships of it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::web::events::EventListener;
use crate::web::host::{Absent, Handle, Interface, JsError, JsFunction, JsValue, Promised};

pub mod console;
pub mod css;
pub mod features;

include!("specs_a.rs");
include!("specs_c.rs");
include!("specs_e.rs");
include!("specs_f.rs");
include!("specs_i.rs");
include!("specs_k.rs");
include!("specs_o.rs");
include!("specs_s.rs");
include!("specs_w.rs");
include!("specs_b.rs");
include!("specs_d.rs");
include!("specs_g.rs");
include!("specs_h.rs");
include!("specs_j.rs");
include!("specs_l.rs");
include!("specs_m.rs");
include!("specs_n.rs");
include!("specs_p.rs");
include!("specs_r.rs");
include!("specs_t.rs");
include!("specs_u.rs");
include!("specs_v.rs");
include!("specs_x.rs");
include!("unions.rs");
include!("exceptions.rs");
include!("events.rs");
