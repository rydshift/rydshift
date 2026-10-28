// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSRuleEditor.NestingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSRuleEditor.NestingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsRuleEditorNestingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "single"))]
    Single,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "list"))]
    List,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compound"))]
    Compound,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "simple"))]
    Simple,
}

/// `AppKit.NSRuleEditor.PredicatePartKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSRuleEditor.PredicatePartKey")
)]
pub struct NsRuleEditorPredicatePartKey {
    pub(crate) absent: Absent,
}

impl Clone for NsRuleEditorPredicatePartKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRuleEditorPredicatePartKey {
    /// `AppKit.NSRuleEditor.PredicatePartKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsRuleEditorPredicatePartKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.leftExpression`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leftExpression", main_actor)
    )]
    pub fn left_expression(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.rightExpression`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rightExpression", main_actor)
    )]
    pub fn right_expression(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.comparisonModifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "comparisonModifier", main_actor)
    )]
    pub fn comparison_modifier(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.options`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "options", main_actor)
    )]
    pub fn options(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.operatorType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "operatorType", main_actor)
    )]
    pub fn operator_type(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.customSelector`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "customSelector", main_actor)
    )]
    pub fn custom_selector(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }

    /// `AppKit.NSRuleEditor.PredicatePartKey.compoundType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "compoundType", main_actor)
    )]
    pub fn compound_type(main: MainThread) -> NsRuleEditorPredicatePartKey {
        main.never()
    }
}

/// `AppKit.NSRuleEditor.RowType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSRuleEditor.RowType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsRuleEditorRowType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "simple"))]
    Simple,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compound"))]
    Compound,
}

/// `AppKit.NSRulerMarker`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSRulerMarker"))]
pub struct NsRulerMarker {
    pub(crate) absent: Absent,
}

impl Clone for NsRulerMarker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRulerMarker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSRulerMarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRulerMarker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRulerMarker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRulerMarker {
    /// `AppKit.NSRulerMarker.init(rulerView:markerLocation:image:imageOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rulerView:markerLocation:image:imageOrigin:)")
    )]
    pub fn with_ruler_view_marker_location_image_image_origin(
        platform: Platform,
        ruler: &NsRulerView,
        location: f64,
        image: &NsImage,
        image_origin: CgPoint,
    ) -> NsRulerMarker {
        let _ = (ruler, location, image, image_origin);
        platform.never()
    }

    /// `AppKit.NSRulerMarker.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsRulerMarker {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSRulerMarker.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruler"))]
    pub fn ruler(&self) -> Option<NsRulerView> {
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.markerLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markerLocation"))]
    pub fn marker_location(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.markerLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markerLocation", set))]
    pub fn set_marker_location(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: &NsImage) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.imageOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageOrigin"))]
    pub fn image_origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.imageOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageOrigin", set))]
    pub fn set_image_origin(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.isMovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovable"))]
    pub fn is_movable(&self) -> bool {
        match self.absent {}
    }
}
