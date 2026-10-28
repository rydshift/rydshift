// What `fido-client-to-authenticator-protocol` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `HMACGetSecretOutput`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct HmacGetSecretOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "output1"))]
    pub output_1: Vec<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "output2"))]
    pub output_2: Option<Vec<u8>>,
}

/// The dictionary `HMACGetSecretInput`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct HmacGetSecretInput {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "salt1"))]
    pub salt_1: Vec<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "salt2"))]
    pub salt_2: Option<Vec<u8>>,
}
