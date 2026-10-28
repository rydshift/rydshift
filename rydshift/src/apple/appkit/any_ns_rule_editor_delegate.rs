// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSRuleEditorDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSRuleEditorDelegate")
)]
pub struct AnyNsRuleEditorDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsRuleEditorDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsRuleEditorDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsRuleEditorDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSRuleEditor.NestingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSRuleEditor.NestingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRuleEditorNestingMode(pub usize);

impl NsRuleEditorNestingMode {
    /// `AppKit.NSRuleEditor.NestingMode.single`.
    pub const SINGLE: NsRuleEditorNestingMode = NsRuleEditorNestingMode(0);

    /// `AppKit.NSRuleEditor.NestingMode.list`.
    pub const LIST: NsRuleEditorNestingMode = NsRuleEditorNestingMode(1);

    /// `AppKit.NSRuleEditor.NestingMode.compound`.
    pub const COMPOUND: NsRuleEditorNestingMode = NsRuleEditorNestingMode(2);

    /// `AppKit.NSRuleEditor.NestingMode.simple`.
    pub const SIMPLE: NsRuleEditorNestingMode = NsRuleEditorNestingMode(3);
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSRuleEditor.RowType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRuleEditorRowType(pub usize);

impl NsRuleEditorRowType {
    /// `AppKit.NSRuleEditor.RowType.simple`.
    pub const SIMPLE: NsRuleEditorRowType = NsRuleEditorRowType(0);

    /// `AppKit.NSRuleEditor.RowType.compound`.
    pub const COMPOUND: NsRuleEditorRowType = NsRuleEditorRowType(1);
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
