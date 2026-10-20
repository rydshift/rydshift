// What `webcrypto` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `JsonWebKey`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct JsonWebKey {
    #[cfg_attr(rydshift, rydshift::host(member = "kty"))]
    pub kty: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "use"))]
    pub use_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "key_ops"))]
    pub key_ops: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "alg"))]
    pub alg: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "ext"))]
    pub ext: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "crv"))]
    pub crv: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "x"))]
    pub x: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "y"))]
    pub y: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "d"))]
    pub d: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "n"))]
    pub n: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "e"))]
    pub e: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "p"))]
    pub p: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "q"))]
    pub q: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "dp"))]
    pub dp: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "dq"))]
    pub dq: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "qi"))]
    pub qi: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "oth"))]
    pub oth: Option<Vec<RsaOtherPrimesInfo>>,
    #[cfg_attr(rydshift, rydshift::host(member = "k"))]
    pub k: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "pub"))]
    pub pub_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "priv"))]
    pub priv_: Option<String>,
}

/// The dictionary `RsaOtherPrimesInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RsaOtherPrimesInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "r"))]
    pub r: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "d"))]
    pub d: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "t"))]
    pub t: Option<String>,
}
