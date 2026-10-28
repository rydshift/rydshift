// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CharacterSet {
    /// `Foundation.CharacterSet.invert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invert()"))]
    pub fn invert(&mut self) {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &CharacterSet) -> CharacterSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &CharacterSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &CharacterSet) -> CharacterSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &CharacterSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.subtracting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:)"))]
    pub fn subtracting(&self, other: &CharacterSet) -> CharacterSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.subtract(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtract(_:)"))]
    pub fn subtract(&mut self, other: &CharacterSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(&self, other: &CharacterSet) -> CharacterSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &CharacterSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.isSuperset(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSuperset(of:)"))]
    pub fn is_superset(&self, other: &CharacterSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CharacterSet {
    /// `Foundation.CharacterSet.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.CocoaError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.CocoaError"))]
pub struct CocoaError {
    pub(crate) absent: Absent,
}

impl Clone for CocoaError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.CocoaError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.CocoaError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.CocoaError.filePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filePath"))]
    pub fn file_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.CocoaError.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.CocoaError.fileNoSuchFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileNoSuchFile"))]
    pub fn file_no_such_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileLocking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileLocking"))]
    pub fn file_locking(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadUnknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadUnknown"))]
    pub fn file_read_unknown(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadNoPermission`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadNoPermission")
    )]
    pub fn file_read_no_permission(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadInvalidFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadInvalidFileName")
    )]
    pub fn file_read_invalid_file_name(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}
