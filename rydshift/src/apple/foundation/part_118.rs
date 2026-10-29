// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Uuid {
    /// `Foundation.UUID.uuid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uuid"))]
    pub fn uuid(&self) -> UuidUuid {
        match self.absent {}
    }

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

    /// `Foundation.UUID.init(uuid:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uuid:)"))]
    pub fn with_uuid(platform: Platform, uuid: UuidWithUuidUuid) -> Uuid {
        let _ = uuid;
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
