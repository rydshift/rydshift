// What `webcrypto` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.crypto`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "crypto", throws))]
    pub fn crypto(&self) -> Result<Crypto, JsError> {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.crypto`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "crypto", throws))]
    pub fn crypto(&self) -> Result<Crypto, JsError> {
        match self.absent {}
    }
}

/// `Crypto`: [MDN](https://developer.mozilla.org/docs/Web/API/Crypto).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Crypto"))]
pub struct Crypto {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Crypto {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Crypto {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Crypto {}

impl Handle for Crypto {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Crypto {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Crypto"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Crypto {
    /// `Crypto.subtle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "subtle"))]
    pub fn subtle(&self) -> SubtleCrypto {
        match self.absent {}
    }

    /// `Crypto.getRandomValues`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getRandomValues", throws))]
    pub fn get_random_values(&self, array: &[u8]) -> Result<Vec<u8>, CryptoGetRandomValuesError> {
        let _ = array;
        match self.absent {}
    }

    /// `Crypto.randomUUID`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "randomUUID"))]
    pub fn random_uuid(&self) -> String {
        match self.absent {}
    }
}

/// `CryptoKey`: [MDN](https://developer.mozilla.org/docs/Web/API/CryptoKey).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CryptoKey"))]
pub struct CryptoKey {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CryptoKey {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CryptoKey {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CryptoKey {}

impl Handle for CryptoKey {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CryptoKey {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CryptoKey"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CryptoKey {
    /// `CryptoKey.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> KeyType {
        match self.absent {}
    }

    /// `CryptoKey.extractable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "extractable"))]
    pub fn extractable(&self) -> bool {
        match self.absent {}
    }

    /// `CryptoKey.algorithm`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "algorithm", throws))]
    pub fn algorithm(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `CryptoKey.usages`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "usages"))]
    pub fn usages(&self) -> JsValue {
        match self.absent {}
    }
}

/// `SubtleCrypto`: [MDN](https://developer.mozilla.org/docs/Web/API/SubtleCrypto).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SubtleCrypto"))]
pub struct SubtleCrypto {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SubtleCrypto {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SubtleCrypto {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SubtleCrypto {}

impl Handle for SubtleCrypto {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SubtleCrypto {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SubtleCrypto"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `SubtleCrypto::unwrap_key`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct SubtleCryptoUnwrapKeyArguments<'a> {
    pub format: KeyFormat,
    pub wrapped_key: &'a [u8],
    pub unwrapping_key: &'a CryptoKey,
    pub unwrap_algorithm: AlgorithmIdentifier,
    pub unwrapped_key_algorithm: AlgorithmIdentifier,
    pub extractable: bool,
    pub key_usages: &'a [KeyUsage],
}
