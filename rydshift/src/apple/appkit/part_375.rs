// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.lastBaselineOffsetFromBottom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lastBaselineOffsetFromBottom")
    )]
    pub fn last_baseline_offset_from_bottom(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.baselineOffsetFromBottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineOffsetFromBottom"))]
    pub fn baseline_offset_from_bottom(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.intrinsicContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intrinsicContentSize"))]
    pub fn intrinsic_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSView.invalidateIntrinsicContentSize()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateIntrinsicContentSize()")
    )]
    pub fn invalidate_intrinsic_content_size(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.contentHuggingPriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentHuggingPriority(for:)")
    )]
    pub fn content_hugging_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSView.setContentHuggingPriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentHuggingPriority(_:for:)")
    )]
    pub fn set_content_hugging_priority(
        &self,
        priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSView.contentCompressionResistancePriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentCompressionResistancePriority(for:)")
    )]
    pub fn content_compression_resistance_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSView.setContentCompressionResistancePriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentCompressionResistancePriority(_:for:)")
    )]
    pub fn set_content_compression_resistance_priority(
        &self,
        priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSView.isHorizontalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontalContentSizeConstraintActive")
    )]
    pub fn is_horizontal_content_size_constraint_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.isHorizontalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontalContentSizeConstraintActive", set)
    )]
    pub fn set_is_horizontal_content_size_constraint_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.isVerticalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isVerticalContentSizeConstraintActive")
    )]
    pub fn is_vertical_content_size_constraint_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.isVerticalContentSizeConstraintActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isVerticalContentSizeConstraintActive", set)
    )]
    pub fn set_is_vertical_content_size_constraint_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.fittingSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fittingSize"))]
    pub fn fitting_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSView.constraintsAffectingLayout(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraintsAffectingLayout(for:)")
    )]
    pub fn constraints_affecting_layout(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> Vec<NsLayoutConstraint> {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSView.hasAmbiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAmbiguousLayout"))]
    pub fn has_ambiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.exerciseAmbiguityInLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "exerciseAmbiguityInLayout()"))]
    pub fn exercise_ambiguity_in_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.noIntrinsicMetric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noIntrinsicMetric"))]
    pub fn no_intrinsic_metric(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSView.pressureConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureConfiguration"))]
    pub fn pressure_configuration(&self) -> Option<NsPressureConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.pressureConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pressureConfiguration", set)
    )]
    pub fn set_pressure_configuration(&self, value: Option<&NsPressureConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.enclosingMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "enclosingMenuItem"))]
    pub fn enclosing_menu_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }
}
