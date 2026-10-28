// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityAnnotationAttributeKey {
    /// `AppKit.NSAccessibility.AnnotationAttributeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilityAnnotationAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.AnnotationAttributeKey.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "label"))]
    pub fn label(platform: Platform) -> NsAccessibilityAnnotationAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.AnnotationAttributeKey.element`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "element"))]
    pub fn element(platform: Platform) -> NsAccessibilityAnnotationAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.AnnotationAttributeKey.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "location"))]
    pub fn location(platform: Platform) -> NsAccessibilityAnnotationAttributeKey {
        platform.never()
    }
}

/// `AppKit.NSAccessibilityAnnotationPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityAnnotationPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityAnnotationPosition(pub isize);

impl NsAccessibilityAnnotationPosition {
    /// `AppKit.NSAccessibilityAnnotationPosition.fullRange`.
    pub const FULL_RANGE: NsAccessibilityAnnotationPosition = NsAccessibilityAnnotationPosition(0);

    /// `AppKit.NSAccessibilityAnnotationPosition.start`.
    pub const START: NsAccessibilityAnnotationPosition = NsAccessibilityAnnotationPosition(1);

    /// `AppKit.NSAccessibilityAnnotationPosition.end`.
    pub const END: NsAccessibilityAnnotationPosition = NsAccessibilityAnnotationPosition(2);
}

/// `AppKit.NSAccessibility.Attribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Attribute")
)]
pub struct NsAccessibilityAttribute {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityAttribute {
    /// `AppKit.NSAccessibility.Attribute.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityAttribute {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "role"))]
    pub fn role(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.roleDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "roleDescription"))]
    pub fn role_description(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.subrole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subrole"))]
    pub fn subrole(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help"))]
    pub fn help(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "value"))]
    pub fn value(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minValue"))]
    pub fn min_value(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "maxValue"))]
    pub fn max_value(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.focused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "focused"))]
    pub fn focused(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }
}

impl NsAccessibilityAttribute {
    /// `AppKit.NSAccessibility.Attribute.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "parent"))]
    pub fn parent(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "children"))]
    pub fn children(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "window"))]
    pub fn window(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.topLevelUIElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLevelUIElement"))]
    pub fn top_level_ui_element(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.selectedChildren`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedChildren"))]
    pub fn selected_children(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.visibleChildren`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visibleChildren"))]
    pub fn visible_children(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "position"))]
    pub fn position(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contents"))]
    pub fn contents(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }
}
