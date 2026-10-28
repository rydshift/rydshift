// What `credential-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PasswordCredentialData`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct PasswordCredentialData {
    #[cfg_attr(rydshift, rydshift::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "iconURL"))]
    pub icon_url: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "origin"))]
    pub origin: String,
    #[cfg_attr(rydshift, rydshift::web(member = "password"))]
    pub password: String,
}

/// The dictionary `FederatedCredentialInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct FederatedCredentialInit {
    #[cfg_attr(rydshift, rydshift::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "iconURL"))]
    pub icon_url: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "origin"))]
    pub origin: String,
    #[cfg_attr(rydshift, rydshift::web(member = "provider"))]
    pub provider: String,
    #[cfg_attr(rydshift, rydshift::web(member = "protocol"))]
    pub protocol: Option<String>,
}

/// The enumeration `CredentialMediationRequirement`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CredentialMediationRequirement {
    #[cfg_attr(rydshift, rydshift::web(value = "silent"))]
    Silent,
    #[cfg_attr(rydshift, rydshift::web(value = "optional"))]
    Optional,
    #[cfg_attr(rydshift, rydshift::web(value = "conditional"))]
    Conditional,
    #[cfg_attr(rydshift, rydshift::web(value = "required"))]
    Required,
}

/// The dictionary `FederatedCredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct FederatedCredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "providers"))]
    pub providers: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "protocols"))]
    pub protocols: Option<Vec<String>>,
}
