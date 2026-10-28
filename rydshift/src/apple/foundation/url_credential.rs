// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLCredential`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLCredential"))]
pub struct UrlCredential {
    pub(crate) absent: Absent,
}

impl Clone for UrlCredential {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlCredential {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLCredential`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlCredential> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlCredential) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlCredential {
    /// `Foundation.URLCredential.persistence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "persistence"))]
    pub fn persistence(&self) -> UrlCredentialPersistence {
        match self.absent {}
    }

    /// `Foundation.URLCredential.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlCredential> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLCredential.init(user:password:persistence:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(user:password:persistence:)")
    )]
    pub fn with_user_password_persistence(
        platform: Platform,
        user: &str,
        password: &str,
        persistence: UrlCredentialPersistence,
    ) -> UrlCredential {
        let _ = (user, password, persistence);
        platform.never()
    }

    /// `Foundation.URLCredential.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLCredential.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password"))]
    pub fn password(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLCredential.hasPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasPassword"))]
    pub fn has_password(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLCredential.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlCredential {
        platform.never()
    }

    /// `Foundation.URLCredential.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.URLCredential.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.URLCredential.Persistence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLCredential.Persistence")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlCredentialPersistence(pub usize);

impl UrlCredentialPersistence {
    /// `Foundation.URLCredential.Persistence.none`.
    pub const NONE: UrlCredentialPersistence = UrlCredentialPersistence(0);

    /// `Foundation.URLCredential.Persistence.forSession`.
    pub const FOR_SESSION: UrlCredentialPersistence = UrlCredentialPersistence(1);

    /// `Foundation.URLCredential.Persistence.permanent`.
    pub const PERMANENT: UrlCredentialPersistence = UrlCredentialPersistence(2);

    /// `Foundation.URLCredential.Persistence.synchronizable`.
    pub const SYNCHRONIZABLE: UrlCredentialPersistence = UrlCredentialPersistence(3);
}

/// `Foundation.URLCredentialStorage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLCredentialStorage")
)]
pub struct UrlCredentialStorage {
    pub(crate) absent: Absent,
}

impl Clone for UrlCredentialStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlCredentialStorage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLCredentialStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlCredentialStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlCredentialStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}
