// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AffineTransform {
    /// `Foundation.AffineTransform.translate(x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "translate(x:y:)", available = "macOS 15.0")
    )]
    pub fn translate(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Foundation.AffineTransform.rotate(byDegrees:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rotate(byDegrees:)", available = "macOS 15.0")
    )]
    pub fn rotate_by_degrees(&mut self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.rotate(byRadians:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rotate(byRadians:)", available = "macOS 15.0")
    )]
    pub fn rotate_by_radians(&mut self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.scale(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scale(_:)", available = "macOS 15.0")
    )]
    pub fn scale(&mut self, scale: f64) {
        let _ = scale;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.scale(x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scale(x:y:)", available = "macOS 15.0")
    )]
    pub fn scale_x_y(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Foundation.AffineTransform.invert()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invert()", available = "macOS 15.0")
    )]
    pub fn invert(&mut self) {
        match self.absent {}
    }

    /// `Foundation.AffineTransform.inverted()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "inverted()", available = "macOS 15.0")
    )]
    pub fn inverted(&self) -> Option<AffineTransform> {
        match self.absent {}
    }

    /// `Foundation.AffineTransform.append(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "append(_:)", available = "macOS 15.0")
    )]
    pub fn append(&mut self, transform: &AffineTransform) {
        let _ = transform;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.prepend(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepend(_:)", available = "macOS 15.0")
    )]
    pub fn prepend(&mut self, transform: &AffineTransform) {
        let _ = transform;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", available = "macOS 15.0")
    )]
    pub fn transform_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}

impl AffineTransform {
    /// `Foundation.AffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", available = "macOS 15.0")
    )]
    pub fn transform_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.description`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "description", available = "macOS 15.0")
    )]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AffineTransform.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "debugDescription", available = "macOS 15.0")
    )]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AffineTransform.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", available = "macOS 15.0")
    )]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.AttributeContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeContainer")
)]
pub struct AttributeContainer {
    pub(crate) absent: Absent,
}

impl Clone for AttributeContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeContainer {
    /// `Foundation.AttributeContainer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributeContainer {
        platform.never()
    }

    /// `Foundation.AttributeContainer.merge(_:mergePolicy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "merge(_:mergePolicy:)"))]
    pub fn merge(
        &mut self,
        other: &AttributeContainer,
        merge_policy: AttributedStringAttributeMergePolicy,
    ) {
        let _ = (other, merge_policy);
        match self.absent {}
    }

    /// `Foundation.AttributeContainer.merging(_:mergePolicy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "merging(_:mergePolicy:)"))]
    pub fn merging(
        &self,
        other: &AttributeContainer,
        merge_policy: AttributedStringAttributeMergePolicy,
    ) -> AttributeContainer {
        let _ = (other, merge_policy);
        match self.absent {}
    }

    /// `Foundation.AttributeContainer.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributeContainer.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AttributeContainer.filter(inheritedByAddedText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "filter(inheritedByAddedText:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn filter(&self, since: Since26_0, inherited_by_added_text: bool) -> AttributeContainer {
        let _ = (since, inherited_by_added_text);
        match self.absent {}
    }
}

/// `Foundation.AttributeScopeCodableConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopeCodableConfiguration")
)]
pub struct AttributeScopeCodableConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopeCodableConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
