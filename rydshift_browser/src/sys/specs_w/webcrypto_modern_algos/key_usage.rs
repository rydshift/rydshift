// What `webcrypto-modern-algos` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `KeyUsage`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyUsage {
    #[cfg_attr(rydshift, rydshift::host(value = "encrypt"))]
    Encrypt,
    #[cfg_attr(rydshift, rydshift::host(value = "decrypt"))]
    Decrypt,
    #[cfg_attr(rydshift, rydshift::host(value = "sign"))]
    Sign,
    #[cfg_attr(rydshift, rydshift::host(value = "verify"))]
    Verify,
    #[cfg_attr(rydshift, rydshift::host(value = "deriveKey"))]
    DeriveKey,
    #[cfg_attr(rydshift, rydshift::host(value = "deriveBits"))]
    DeriveBits,
    #[cfg_attr(rydshift, rydshift::host(value = "wrapKey"))]
    WrapKey,
    #[cfg_attr(rydshift, rydshift::host(value = "unwrapKey"))]
    UnwrapKey,
    #[cfg_attr(rydshift, rydshift::host(value = "encapsulateKey"))]
    EncapsulateKey,
    #[cfg_attr(rydshift, rydshift::host(value = "encapsulateBits"))]
    EncapsulateBits,
    #[cfg_attr(rydshift, rydshift::host(value = "decapsulateKey"))]
    DecapsulateKey,
    #[cfg_attr(rydshift, rydshift::host(value = "decapsulateBits"))]
    DecapsulateBits,
}

/// The enumeration `KeyFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "raw-public"))]
    RawPublic,
    #[cfg_attr(rydshift, rydshift::host(value = "raw-private"))]
    RawPrivate,
    #[cfg_attr(rydshift, rydshift::host(value = "raw-seed"))]
    RawSeed,
    #[cfg_attr(rydshift, rydshift::host(value = "raw-secret"))]
    RawSecret,
    #[cfg_attr(rydshift, rydshift::host(value = "raw"))]
    Raw,
    #[cfg_attr(rydshift, rydshift::host(value = "spki"))]
    Spki,
    #[cfg_attr(rydshift, rydshift::host(value = "pkcs8"))]
    Pkcs8,
    #[cfg_attr(rydshift, rydshift::host(value = "jwk"))]
    Jwk,
}
