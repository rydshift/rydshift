// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MorphologyPronoun {
    /// `Foundation.Morphology.Pronoun.pronoun`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronoun"))]
    pub fn pronoun(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.Pronoun.pronoun`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronoun", set))]
    pub fn set_pronoun(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.Pronoun.morphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "morphology"))]
    pub fn morphology(&self) -> Morphology {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.Pronoun.morphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "morphology", set))]
    pub fn set_morphology(&mut self, value: &Morphology) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.Pronoun.dependentMorphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dependentMorphology"))]
    pub fn dependent_morphology(&self) -> Option<Morphology> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.Pronoun.dependentMorphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dependentMorphology", set))]
    pub fn set_dependent_morphology(&mut self, value: Option<&Morphology>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.Pronoun.init(pronoun:morphology:dependentMorphology:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pronoun:morphology:dependentMorphology:)")
    )]
    pub fn with_pronoun_morphology_dependent_morphology(
        platform: Platform,
        pronoun: &str,
        morphology: &Morphology,
        dependent_morphology: Option<&Morphology>,
    ) -> MorphologyPronoun {
        let _ = (pronoun, morphology, dependent_morphology);
        platform.never()
    }

    /// `Foundation.Morphology.Pronoun.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Morphology.PronounType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.PronounType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyPronounType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "personal"))]
    Personal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reflexive"))]
    Reflexive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "possessive"))]
    Possessive,
}

/// `Foundation.NetService.ErrorCode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NetService.ErrorCode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetServiceErrorCode(pub isize);

impl NetServiceErrorCode {
    /// `Foundation.NetService.ErrorCode.unknownError`.
    pub const UNKNOWN_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72000);

    /// `Foundation.NetService.ErrorCode.collisionError`.
    pub const COLLISION_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72001);

    /// `Foundation.NetService.ErrorCode.notFoundError`.
    pub const NOT_FOUND_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72002);

    /// `Foundation.NetService.ErrorCode.activityInProgress`.
    pub const ACTIVITY_IN_PROGRESS: NetServiceErrorCode = NetServiceErrorCode(-72003);

    /// `Foundation.NetService.ErrorCode.badArgumentError`.
    pub const BAD_ARGUMENT_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72004);

    /// `Foundation.NetService.ErrorCode.cancelledError`.
    pub const CANCELLED_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72005);

    /// `Foundation.NetService.ErrorCode.invalidError`.
    pub const INVALID_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72006);

    /// `Foundation.NetService.ErrorCode.timeoutError`.
    pub const TIMEOUT_ERROR: NetServiceErrorCode = NetServiceErrorCode(-72007);

    /// `Foundation.NetService.ErrorCode.missingRequiredConfigurationError`.
    pub const MISSING_REQUIRED_CONFIGURATION_ERROR: NetServiceErrorCode =
        NetServiceErrorCode(-72008);
}

/// `Foundation.NetService.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NetService.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetServiceOptions(pub usize);

impl NetServiceOptions {
    /// `Foundation.NetService.Options.noAutoRename`.
    pub const NO_AUTO_RENAME: NetServiceOptions = NetServiceOptions(1);

    /// `Foundation.NetService.Options.listenForConnections`.
    pub const LISTEN_FOR_CONNECTIONS: NetServiceOptions = NetServiceOptions(2);
}

impl std::ops::BitOr for NetServiceOptions {
    type Output = NetServiceOptions;

    fn bitor(self, other: NetServiceOptions) -> NetServiceOptions {
        NetServiceOptions(self.0 | other.0)
    }
}

/// `Foundation.Notification`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Notification"))]
pub struct Notification {
    pub(crate) absent: Absent,
}

impl Clone for Notification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Notification {
    /// `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsNotificationName {
        match self.absent {}
    }

    /// Sets `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &NsNotificationName) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Notification.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NotificationCenter")
)]
pub struct NotificationCenter {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NotificationCenter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NotificationCenter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NotificationCenter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
