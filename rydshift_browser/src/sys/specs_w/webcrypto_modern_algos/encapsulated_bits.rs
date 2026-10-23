// What `webcrypto-modern-algos` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `EncapsulatedBits`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct EncapsulatedBits {
    #[cfg_attr(rydshift, rydshift::host(member = "sharedKey"))]
    pub shared_key: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift::host(member = "ciphertext"))]
    pub ciphertext: Option<Vec<u8>>,
}
