// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.rulerView(_:shouldMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldMove:)"))]
    pub fn ruler_view_should_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:willMove:toLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willMove:toLocation:)")
    )]
    pub fn ruler_view_will_move_to_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didMove:)"))]
    pub fn ruler_view_did_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:shouldRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldRemove:)"))]
    pub fn ruler_view_should_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didRemove:)"))]
    pub fn ruler_view_did_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:shouldAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldAdd:)"))]
    pub fn ruler_view_should_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:willAdd:atLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willAdd:atLocation:)")
    )]
    pub fn ruler_view_will_add_at_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didAdd:)"))]
    pub fn ruler_view_did_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }
}
