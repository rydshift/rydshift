// What `webcrypto` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SubtleCrypto {
    /// `SubtleCrypto.encrypt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encrypt", throws, promise))]
    pub fn encrypt(
        &self,
        algorithm: AlgorithmIdentifier,
        key: &CryptoKey,
        data: &[u8],
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, key, data);
        match self.absent {}
    }

    /// `SubtleCrypto.decrypt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decrypt", throws, promise))]
    pub fn decrypt(
        &self,
        algorithm: AlgorithmIdentifier,
        key: &CryptoKey,
        data: &[u8],
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, key, data);
        match self.absent {}
    }

    /// `SubtleCrypto.sign`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sign", throws, promise))]
    pub fn sign(
        &self,
        algorithm: AlgorithmIdentifier,
        key: &CryptoKey,
        data: &[u8],
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, key, data);
        match self.absent {}
    }

    /// `SubtleCrypto.verify`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "verify", throws, promise))]
    pub fn verify(
        &self,
        algorithm: AlgorithmIdentifier,
        key: &CryptoKey,
        signature: &[u8],
        data: &[u8],
    ) -> Promised<Result<bool, JsError>> {
        let _ = (algorithm, key, signature, data);
        match self.absent {}
    }

    /// `SubtleCrypto.digest`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "digest", throws, promise))]
    pub fn digest(
        &self,
        algorithm: AlgorithmIdentifier,
        data: &[u8],
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, data);
        match self.absent {}
    }

    /// `SubtleCrypto.generateKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "generateKey", throws, promise))]
    pub fn generate_key(
        &self,
        algorithm: AlgorithmIdentifier,
        extractable: bool,
        key_usages: &[KeyUsage],
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (algorithm, extractable, key_usages);
        match self.absent {}
    }

    /// `SubtleCrypto.deriveKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deriveKey", throws, promise))]
    pub fn derive_key(
        &self,
        algorithm: AlgorithmIdentifier,
        base_key: &CryptoKey,
        derived_key_type: AlgorithmIdentifier,
        extractable: bool,
        key_usages: &[KeyUsage],
    ) -> Promised<Result<CryptoKey, JsError>> {
        let _ = (
            algorithm,
            base_key,
            derived_key_type,
            extractable,
            key_usages,
        );
        match self.absent {}
    }

    /// `SubtleCrypto.deriveBits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deriveBits", throws, promise))]
    pub fn derive_bits(
        &self,
        algorithm: AlgorithmIdentifier,
        base_key: &CryptoKey,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, base_key);
        match self.absent {}
    }

    /// `SubtleCrypto.deriveBits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deriveBits", throws, promise))]
    pub fn derive_bits_with_length(
        &self,
        algorithm: AlgorithmIdentifier,
        base_key: &CryptoKey,
        length: Option<u32>,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (algorithm, base_key, length);
        match self.absent {}
    }

    /// `SubtleCrypto.importKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "importKey", throws, promise))]
    pub fn import_key(
        &self,
        format: KeyFormat,
        key_data: BufferSourceOrJsonWebKey,
        algorithm: AlgorithmIdentifier,
        extractable: bool,
        key_usages: &[KeyUsage],
    ) -> Promised<Result<CryptoKey, JsError>> {
        let _ = (format, key_data, algorithm, extractable, key_usages);
        match self.absent {}
    }
}

impl SubtleCrypto {
    /// `SubtleCrypto.exportKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "exportKey", throws, promise))]
    pub fn export_key(
        &self,
        format: KeyFormat,
        key: &CryptoKey,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (format, key);
        match self.absent {}
    }

    /// `SubtleCrypto.wrapKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "wrapKey", throws, promise))]
    pub fn wrap_key(
        &self,
        format: KeyFormat,
        key: &CryptoKey,
        wrapping_key: &CryptoKey,
        wrap_algorithm: AlgorithmIdentifier,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (format, key, wrapping_key, wrap_algorithm);
        match self.absent {}
    }

    /// `SubtleCrypto.unwrapKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unwrapKey", throws, promise))]
    pub fn unwrap_key(
        &self,
        arguments: SubtleCryptoUnwrapKeyArguments<'_>,
    ) -> Promised<Result<CryptoKey, JsError>> {
        let _ = arguments;
        match self.absent {}
    }
}

impl Global {
    /// `Global.crypto`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crypto", throws))]
    pub fn crypto(&self) -> Result<Crypto, JsError> {
        match self.absent {}
    }
}

/// The enumeration `KeyType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "public"))]
    Public,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "private"))]
    Private,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "secret"))]
    Secret,
}

/// The dictionary `CryptoKeyPair`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CryptoKeyPair {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "publicKey"))]
    pub public_key: Option<CryptoKey>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "privateKey"))]
    pub private_key: Option<CryptoKey>,
}
