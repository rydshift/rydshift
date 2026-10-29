// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CharacterSet {
    /// `Foundation.CharacterSet.urlPasswordAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPasswordAllowed"))]
    pub fn url_password_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlHostAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlHostAllowed"))]
    pub fn url_host_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlPathAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPathAllowed"))]
    pub fn url_path_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlQueryAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlQueryAllowed"))]
    pub fn url_query_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlFragmentAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlFragmentAllowed"))]
    pub fn url_fragment_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.bitmapRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapRepresentation"))]
    pub fn bitmap_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.inverted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inverted"))]
    pub fn inverted(&self) -> CharacterSet {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.hasMember(inPlane:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasMember(inPlane:)"))]
    pub fn has_member(&self, plane: u8) -> bool {
        let _ = plane;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.insert(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(charactersIn:)"))]
    pub fn insert(&mut self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.remove(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(charactersIn:)"))]
    pub fn remove(&mut self, string: &str) {
        let _ = string;
        match self.absent {}
    }
}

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

/// `Foundation.ComparisonResult`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.ComparisonResult"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ComparisonResult(pub isize);

impl ComparisonResult {
    /// `Foundation.ComparisonResult.orderedAscending`.
    pub const ORDERED_ASCENDING: ComparisonResult = ComparisonResult(-1);

    /// `Foundation.ComparisonResult.orderedSame`.
    pub const ORDERED_SAME: ComparisonResult = ComparisonResult(0);

    /// `Foundation.ComparisonResult.orderedDescending`.
    pub const ORDERED_DESCENDING: ComparisonResult = ComparisonResult(1);
}

/// `Foundation.Date`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Date"))]
pub struct Date {
    pub(crate) absent: Absent,
}

impl Clone for Date {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
