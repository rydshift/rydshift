// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPredicateEditor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPredicateEditor", main_actor)
)]
pub struct NsPredicateEditor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPredicateEditor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPredicateEditor {
    /// The value as a `AppKit.NSRuleEditor`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_rule_editor(&self) -> NsRuleEditor {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSPredicateEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPredicateEditor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPredicateEditor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPredicateEditor {
    /// `AppKit.NSPredicateEditor.rowTemplates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowTemplates"))]
    pub fn row_templates(&self) -> Vec<NsPredicateEditorRowTemplate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPredicateEditor.rowTemplates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowTemplates", set))]
    pub fn set_row_templates(&self, value: &[&NsPredicateEditorRowTemplate]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditor.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsPredicateEditor {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSPredicateEditor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPredicateEditor> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPredicateEditor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPredicateEditor {
        main.never()
    }
}

/// `AppKit.NSPredicateEditorRowTemplate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPredicateEditorRowTemplate")
)]
pub struct NsPredicateEditorRowTemplate {
    pub(crate) absent: Absent,
}

impl Clone for NsPredicateEditorRowTemplate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPredicateEditorRowTemplate {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPredicateEditorRowTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPredicateEditorRowTemplate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPredicateEditorRowTemplate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPredicateEditorRowTemplate {
    /// `AppKit.NSPredicateEditorRowTemplate.match(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "match(for:)"))]
    pub fn match_(&self, predicate: &NsPredicate) -> f64 {
        let _ = predicate;
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.templateViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "templateViews"))]
    pub fn template_views(&self) -> Vec<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.setPredicate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPredicate(_:)"))]
    pub fn set_predicate(&self, predicate: &NsPredicate) {
        let _ = predicate;
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.predicate(withSubpredicates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "predicate(withSubpredicates:)")
    )]
    pub fn predicate(&self, subpredicates: Option<&[&NsPredicate]>) -> NsPredicate {
        let _ = subpredicates;
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.displayableSubpredicates(of:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "displayableSubpredicates(of:)")
    )]
    pub fn displayable_subpredicates(&self, predicate: &NsPredicate) -> Option<Vec<NsPredicate>> {
        let _ = predicate;
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.init(leftExpressions:rightExpressions:modifier:operators:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(leftExpressions:rightExpressions:modifier:operators:options:)"
        )
    )]
    pub fn with_left_expressions_right_expressions_modifier_operators_options(
        platform: Platform,
        left_expressions: &[&NsExpression],
        right_expressions: &[&NsExpression],
        modifier: NsComparisonPredicateModifier,
        operators: &[&NsNumber],
        options: isize,
    ) -> NsPredicateEditorRowTemplate {
        let _ = (
            left_expressions,
            right_expressions,
            modifier,
            operators,
            options,
        );
        platform.never()
    }

    /// `AppKit.NSPredicateEditorRowTemplate.init(compoundTypes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(compoundTypes:)"))]
    pub fn with_compound_types(
        platform: Platform,
        compound_types: &[&NsNumber],
    ) -> NsPredicateEditorRowTemplate {
        let _ = compound_types;
        platform.never()
    }

    /// `AppKit.NSPredicateEditorRowTemplate.leftExpressions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftExpressions"))]
    pub fn left_expressions(&self) -> Option<Vec<NsExpression>> {
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.rightExpressions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightExpressions"))]
    pub fn right_expressions(&self) -> Option<Vec<NsExpression>> {
        match self.absent {}
    }

    /// `AppKit.NSPredicateEditorRowTemplate.modifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifier"))]
    pub fn modifier(&self) -> NsComparisonPredicateModifier {
        match self.absent {}
    }
}
