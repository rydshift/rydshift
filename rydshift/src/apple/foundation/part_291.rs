// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UserDefaults {
    /// `Foundation.UserDefaults.volatileDomainNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volatileDomainNames"))]
    pub fn volatile_domain_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.UserDefaults.removeVolatileDomain(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeVolatileDomain(forName:)")
    )]
    pub fn remove_volatile_domain(&self, domain_name: &str) {
        let _ = domain_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.removePersistentDomain(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removePersistentDomain(forName:)")
    )]
    pub fn remove_persistent_domain(&self, domain_name: &str) {
        let _ = domain_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.synchronize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "synchronize()"))]
    pub fn synchronize(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UserDefaults.objectIsForced(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectIsForced(forKey:)"))]
    pub fn object_is_forced_for_key(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.objectIsForced(forKey:inDomain:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "objectIsForced(forKey:inDomain:)")
    )]
    pub fn object_is_forced_for_key_in_domain(&self, key: &str, domain: &str) -> bool {
        let _ = (key, domain);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.globalDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "globalDomain"))]
    pub fn global_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.UserDefaults.argumentDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "argumentDomain"))]
    pub fn argument_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.UserDefaults.registrationDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "registrationDomain"))]
    pub fn registration_domain(platform: Platform) -> String {
        platform.never()
    }
}

/// `Foundation.UUID`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.UUID"))]
pub struct Uuid {
    absent: Absent,
}

impl Clone for Uuid {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Uuid {
    /// `Foundation.UUID.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Uuid {
        platform.never()
    }

    /// `Foundation.UUID.init(uuidString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uuidString:)"))]
    pub fn with_uuid_string(platform: Platform, string: &str) -> Option<Uuid> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.UUID.uuidString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uuidString"))]
    pub fn uuid_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UUID.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UUID.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UUID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.ValueTransformer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ValueTransformer"))]
pub struct ValueTransformer {
    absent: Absent,
}

impl Clone for ValueTransformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ValueTransformer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.ValueTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ValueTransformer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ValueTransformer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl ValueTransformer {
    /// `Foundation.ValueTransformer.allowsReverseTransformation()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "allowsReverseTransformation()")
    )]
    pub fn allows_reverse_transformation(platform: Platform) -> bool {
        platform.never()
    }

    /// `Foundation.ValueTransformer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ValueTransformer {
        platform.never()
    }
}

/// `Foundation.XMLDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLDocument",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct XmlDocument {
    absent: Absent,
}

impl Clone for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmlDocument {
    /// The value as a `Foundation.XMLNode`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_xml_node(&self) -> XmlNode {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.XMLDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmlDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmlDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}
