// What `encrypted-media` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaKeySystemMediaCapability`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaKeySystemMediaCapability {
    #[cfg_attr(rydshift, rydshift::host(member = "contentType"))]
    pub content_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "encryptionScheme"))]
    pub encryption_scheme: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "robustness"))]
    pub robustness: Option<String>,
}

/// The enumeration `MediaKeysRequirement`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaKeysRequirement {
    #[cfg_attr(rydshift, rydshift::host(value = "required"))]
    Required,
    #[cfg_attr(rydshift, rydshift::host(value = "optional"))]
    Optional,
    #[cfg_attr(rydshift, rydshift::host(value = "not-allowed"))]
    NotAllowed,
}
