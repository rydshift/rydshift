// What `webcrypto` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `JsonWebKey`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct JsonWebKey {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "kty"))]
    pub kty: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "use"))]
    pub use_: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "key_ops"))]
    pub key_ops: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alg"))]
    pub alg: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ext"))]
    pub ext: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "crv"))]
    pub crv: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "d"))]
    pub d: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "n"))]
    pub n: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "e"))]
    pub e: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p"))]
    pub p: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "q"))]
    pub q: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dp"))]
    pub dp: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dq"))]
    pub dq: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "qi"))]
    pub qi: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "oth"))]
    pub oth: Option<Vec<RsaOtherPrimesInfo>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "k"))]
    pub k: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pub"))]
    pub pub_: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "priv"))]
    pub priv_: Option<String>,
}

/// The dictionary `RsaOtherPrimesInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RsaOtherPrimesInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "r"))]
    pub r: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "d"))]
    pub d: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "t"))]
    pub t: Option<String>,
}
