// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPersonNameComponents {
    /// `Foundation.NSPersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname"))]
    pub fn nickname(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nickname", set))]
    pub fn set_nickname(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phoneticRepresentation"))]
    pub fn phonetic_representation(&self) -> Option<PersonNameComponents> {
        match self.absent {}
    }

    /// Sets `Foundation.NSPersonNameComponents.phoneticRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "phoneticRepresentation", set)
    )]
    pub fn set_phonetic_representation(&self, value: Option<&PersonNameComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPersonNameComponents> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSPersonNameComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPersonNameComponents {
        platform.never()
    }

    /// `Foundation.NSPersonNameComponents.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSPersonNameComponents.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSPointerArray`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSPointerArray"))]
pub struct NsPointerArray {
    pub(crate) absent: Absent,
}

impl Clone for NsPointerArray {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPointerArray {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPointerArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPointerArray> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPointerArray) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPointerArray {
    /// `Foundation.NSPointerArray.init(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(options:)"))]
    pub fn with_options(platform: Platform, options: NsPointerFunctionsOptions) -> NsPointerArray {
        let _ = options;
        platform.never()
    }

    /// `Foundation.NSPointerArray.init(pointerFunctions:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointerFunctions:)"))]
    pub fn with_pointer_functions(
        platform: Platform,
        functions: &NsPointerFunctions,
    ) -> NsPointerArray {
        let _ = functions;
        platform.never()
    }

    /// `Foundation.NSPointerArray.pointerFunctions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointerFunctions"))]
    pub fn pointer_functions(&self) -> NsPointerFunctions {
        match self.absent {}
    }

    /// `Foundation.NSPointerArray.removePointer(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removePointer(at:)"))]
    pub fn remove_pointer(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSPointerArray.compact()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compact()"))]
    pub fn compact(&self) {
        match self.absent {}
    }

    /// `Foundation.NSPointerArray.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSPointerArray.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count", set))]
    pub fn set_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSPointerArray.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPointerArray> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSPointerArray.strongObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "strongObjects()"))]
    pub fn strong_objects(platform: Platform) -> NsPointerArray {
        platform.never()
    }

    /// `Foundation.NSPointerArray.weakObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "weakObjects()"))]
    pub fn weak_objects(platform: Platform) -> NsPointerArray {
        platform.never()
    }
}

impl NsPointerArray {
    /// `Foundation.NSPointerArray.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPointerArray {
        platform.never()
    }

    /// `Foundation.NSPointerArray.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSPointerArray.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
