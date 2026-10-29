// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRulerView {
    /// `AppKit.NSRulerView.registerUnit(withName:abbreviation:unitToPointsConversionFactor:stepUpCycle:stepDownCycle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "registerUnit(withName:abbreviation:unitToPointsConversionFactor:stepUpCycle:stepDownCycle:)"
        )
    )]
    pub fn register_unit(
        main: MainThread,
        unit_name: &NsRulerViewUnitName,
        abbreviation: &str,
        conversion_factor: f64,
        step_up_cycle: &[&NsNumber],
        step_down_cycle: &[&NsNumber],
    ) {
        let _ = (
            unit_name,
            abbreviation,
            conversion_factor,
            step_up_cycle,
            step_down_cycle,
        );
        main.never()
    }

    /// `AppKit.NSRulerView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsRulerView {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSRulerView.init(scrollView:orientation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(scrollView:orientation:)"))]
    pub fn with_scroll_view_orientation(
        main: MainThread,
        scroll_view: Option<&NsScrollView>,
        orientation: NsRulerViewOrientation,
    ) -> NsRulerView {
        let _ = (scroll_view, orientation);
        main.never()
    }

    /// `AppKit.NSRulerView.scrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollView"))]
    pub fn scroll_view(&self) -> Option<NsScrollView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.scrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollView", set))]
    pub fn set_scroll_view(&self, value: Option<&NsScrollView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> NsRulerViewOrientation {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsRulerViewOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.baselineLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineLocation"))]
    pub fn baseline_location(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSRulerView.requiredThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiredThickness"))]
    pub fn required_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSRulerView.ruleThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruleThickness"))]
    pub fn rule_thickness(&self) -> f64 {
        match self.absent {}
    }
}

impl NsRulerView {
    /// Sets `AppKit.NSRulerView.ruleThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruleThickness", set))]
    pub fn set_rule_thickness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.reservedThicknessForMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForMarkers")
    )]
    pub fn reserved_thickness_for_markers(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.reservedThicknessForMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForMarkers", set)
    )]
    pub fn set_reserved_thickness_for_markers(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.reservedThicknessForAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForAccessoryView")
    )]
    pub fn reserved_thickness_for_accessory_view(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.reservedThicknessForAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForAccessoryView", set)
    )]
    pub fn set_reserved_thickness_for_accessory_view(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.measurementUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementUnits"))]
    pub fn measurement_units(&self) -> NsRulerViewUnitName {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.measurementUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementUnits", set))]
    pub fn set_measurement_units(&self, value: &NsRulerViewUnitName) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.originOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originOffset"))]
    pub fn origin_offset(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.originOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originOffset", set))]
    pub fn set_origin_offset(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.clientView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clientView"))]
    pub fn client_view(&self) -> Option<NsView> {
        match self.absent {}
    }
}
