// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSLayoutYAxisAnchor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutYAxisAnchor"))]
pub struct NsLayoutYAxisAnchor {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutYAxisAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutYAxisAnchor {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutYAxisAnchor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLayoutYAxisAnchor {
    /// `AppKit.NSLayoutYAxisAnchor.anchorWithOffset(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "anchorWithOffset(to:)"))]
    pub fn anchor_with_offset(&self, other_anchor: &NsLayoutYAxisAnchor) -> NsLayoutDimension {
        let _ = other_anchor;
        match self.absent {}
    }

    /// `AppKit.NSLayoutYAxisAnchor.constraint(equalToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalToSystemSpacingBelow:multiplier:)")
    )]
    pub fn constraint_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `AppKit.NSLayoutYAxisAnchor.constraint(greaterThanOrEqualToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(greaterThanOrEqualToSystemSpacingBelow:multiplier:)"
        )
    )]
    pub fn constraint_greater_than_or_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `AppKit.NSLayoutYAxisAnchor.constraint(lessThanOrEqualToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(lessThanOrEqualToSystemSpacingBelow:multiplier:)"
        )
    )]
    pub fn constraint_less_than_or_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `AppKit.NSLayoutYAxisAnchor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutYAxisAnchor> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSLayoutYAxisAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutYAxisAnchor {
        platform.never()
    }
}

/// `AppKit.NSLevelIndicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSLevelIndicator", main_actor)
)]
pub struct NsLevelIndicator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLevelIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsLevelIndicator {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLevelIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLevelIndicator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLevelIndicator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLevelIndicator {
    /// `AppKit.NSLevelIndicator.levelIndicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelIndicatorStyle"))]
    pub fn level_indicator_style(&self) -> NsLevelIndicatorStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.levelIndicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelIndicatorStyle", set))]
    pub fn set_level_indicator_style(&self, value: NsLevelIndicatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.warningValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningValue"))]
    pub fn warning_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.warningValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningValue", set))]
    pub fn set_warning_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
