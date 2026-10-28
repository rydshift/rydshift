// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiToolTipConfiguration {
    /// `UIKit.UIToolTipConfiguration.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect"))]
    pub fn source_rect(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// `UIKit.UIToolTipConfiguration.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIToolTipConfiguration.init(toolTip:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(toolTip:)"))]
    pub fn with_tool_tip(main: MainThread, tool_tip: &str) -> UiToolTipConfiguration {
        let _ = tool_tip;
        main.never()
    }

    /// `UIKit.UIToolTipConfiguration.init(toolTip:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(toolTip:in:)"))]
    pub fn with_tool_tip_in(
        main: MainThread,
        tool_tip: &str,
        source_rect: CgRect,
    ) -> UiToolTipConfiguration {
        let _ = (tool_tip, source_rect);
        main.never()
    }
}

/// `UIKit.UIToolTipInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIToolTipInteraction", main_actor)
)]
pub struct UiToolTipInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolTipInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolTipInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolTipInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolTipInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolTipInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiToolTipInteraction {
    /// `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip"))]
    pub fn default_tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip", set))]
    pub fn set_default_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolTipInteraction {
        main.never()
    }

    /// `UIKit.UIToolTipInteraction.init(defaultToolTip:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(defaultToolTip:)"))]
    pub fn with_default_tool_tip(main: MainThread, default_tool_tip: &str) -> UiToolTipInteraction {
        let _ = default_tool_tip;
        main.never()
    }
}

/// `UIKit.UIToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIToolbar", main_actor))]
pub struct UiToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolbar {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}
