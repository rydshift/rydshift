// What `webcrypto-modern-algos` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `SubtleCrypto::decapsulate_key`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct SubtleCryptoDecapsulateKeyArguments<'a> {
    pub decapsulation_algorithm: AlgorithmIdentifier,
    pub decapsulation_key: &'a CryptoKey,
    pub ciphertext: &'a [u8],
    pub shared_key_algorithm: AlgorithmIdentifier,
    pub extractable: bool,
    pub key_usages: &'a [KeyUsage],
}

impl SubtleCrypto {
    /// `SubtleCrypto.encapsulateKey`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.encapsulateKey`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "encapsulateKey", throws, promise)
    )]
    pub fn encapsulate_key(
        &self,
        feature: crate::web::sys::features::SubtleCryptoEncapsulateKey,
        encapsulation_algorithm: AlgorithmIdentifier,
        encapsulation_key: &CryptoKey,
        shared_key_algorithm: AlgorithmIdentifier,
        extractable: bool,
        key_usages: &[KeyUsage],
    ) -> Promised<Result<EncapsulatedKey, JsError>> {
        let _ = (
            feature,
            encapsulation_algorithm,
            encapsulation_key,
            shared_key_algorithm,
            extractable,
            key_usages,
        );
        match self.absent {}
    }

    /// `SubtleCrypto.encapsulateBits`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.encapsulateBits`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "encapsulateBits", throws, promise)
    )]
    pub fn encapsulate_bits(
        &self,
        feature: crate::web::sys::features::SubtleCryptoEncapsulateBits,
        encapsulation_algorithm: AlgorithmIdentifier,
        encapsulation_key: &CryptoKey,
    ) -> Promised<Result<EncapsulatedBits, JsError>> {
        let _ = (feature, encapsulation_algorithm, encapsulation_key);
        match self.absent {}
    }

    /// `SubtleCrypto.decapsulateKey`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.decapsulateKey`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "decapsulateKey", throws, promise)
    )]
    pub fn decapsulate_key(
        &self,
        feature: crate::web::sys::features::SubtleCryptoDecapsulateKey,
        arguments: SubtleCryptoDecapsulateKeyArguments<'_>,
    ) -> Promised<Result<CryptoKey, JsError>> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `SubtleCrypto.decapsulateBits`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.decapsulateBits`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "decapsulateBits", throws, promise)
    )]
    pub fn decapsulate_bits(
        &self,
        feature: crate::web::sys::features::SubtleCryptoDecapsulateBits,
        decapsulation_algorithm: AlgorithmIdentifier,
        decapsulation_key: &CryptoKey,
        ciphertext: &[u8],
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (
            feature,
            decapsulation_algorithm,
            decapsulation_key,
            ciphertext,
        );
        match self.absent {}
    }

    /// `SubtleCrypto.getPublicKey`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.getPublicKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPublicKey", throws, promise))]
    pub fn get_public_key(
        &self,
        feature: crate::web::sys::features::SubtleCryptoGetPublicKey,
        key: &CryptoKey,
        key_usages: &[KeyUsage],
    ) -> Promised<Result<CryptoKey, JsError>> {
        let _ = (feature, key, key_usages);
        match self.absent {}
    }

    /// `SubtleCrypto.supports`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.supports_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "SubtleCrypto.supports", throws)
    )]
    pub fn supports_with_str_and_algorithm_identifier(
        scope: &Global,
        feature: crate::web::sys::features::SubtleCryptoSupports,
        operation: &str,
        algorithm: AlgorithmIdentifier,
    ) -> Result<bool, JsError> {
        let _ = (feature, operation, algorithm);
        match scope.absent {}
    }

    /// `SubtleCrypto.supports`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.supports_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "SubtleCrypto.supports", throws)
    )]
    pub fn supports_with_str_and_algorithm_identifier_and_unsigned_long(
        scope: &Global,
        feature: crate::web::sys::features::SubtleCryptoSupports,
        operation: &str,
        algorithm: AlgorithmIdentifier,
        length: Option<u32>,
    ) -> Result<bool, JsError> {
        let _ = (feature, operation, algorithm, length);
        match scope.absent {}
    }

    /// `SubtleCrypto.supports`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.supports_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "SubtleCrypto.supports", throws)
    )]
    pub fn supports_with_str_and_algorithm_identifier_and_algorithm_identifier(
        scope: &Global,
        feature: crate::web::sys::features::SubtleCryptoSupports,
        operation: &str,
        algorithm: AlgorithmIdentifier,
        additional_algorithm: AlgorithmIdentifier,
    ) -> Result<bool, JsError> {
        let _ = (feature, operation, algorithm, additional_algorithm);
        match scope.absent {}
    }
}

/// The enumeration `KeyUsage`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyUsage {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "encrypt"))]
    Encrypt,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decrypt"))]
    Decrypt,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sign"))]
    Sign,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "verify"))]
    Verify,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "deriveKey"))]
    DeriveKey,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "deriveBits"))]
    DeriveBits,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "wrapKey"))]
    WrapKey,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unwrapKey"))]
    UnwrapKey,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "encapsulateKey"))]
    EncapsulateKey,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "encapsulateBits"))]
    EncapsulateBits,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decapsulateKey"))]
    DecapsulateKey,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decapsulateBits"))]
    DecapsulateBits,
}

/// The enumeration `KeyFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw-public"))]
    RawPublic,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw-private"))]
    RawPrivate,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw-seed"))]
    RawSeed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw-secret"))]
    RawSecret,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw"))]
    Raw,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "spki"))]
    Spki,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pkcs8"))]
    Pkcs8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "jwk"))]
    Jwk,
}

/// The dictionary `EncapsulatedKey`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct EncapsulatedKey {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sharedKey"))]
    pub shared_key: Option<CryptoKey>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ciphertext"))]
    pub ciphertext: Option<Vec<u8>>,
}
