// What `fedcm` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `IdentityCredentialRequestOptionsMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdentityCredentialRequestOptionsMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "passive"))]
    Passive,
}
