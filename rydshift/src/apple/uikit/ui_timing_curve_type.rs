// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITimingCurveType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITimingCurveType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTimingCurveType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "builtin"))]
    Builtin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cubic"))]
    Cubic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "spring"))]
    Spring,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "composed"))]
    Composed,
}

/// `UIKit.UITitlebar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITitlebar", main_actor, available = "macCatalyst 18.0")
)]
pub struct UiTitlebar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTitlebar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTitlebar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITitlebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTitlebar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTitlebar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTitlebar {
    /// `UIKit.UITitlebar.autoHidesToolbarInFullScreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "autoHidesToolbarInFullScreen",
            available = "macCatalyst 18.0"
        )
    )]
    pub fn auto_hides_toolbar_in_full_screen(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITitlebar.autoHidesToolbarInFullScreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "autoHidesToolbarInFullScreen",
            set,
            available = "macCatalyst 18.0"
        )
    )]
    pub fn set_auto_hides_toolbar_in_full_screen(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITitlebar.representedURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "representedURL", available = "macCatalyst 18.0")
    )]
    pub fn represented_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `UIKit.UITitlebar.representedURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "representedURL", set, available = "macCatalyst 18.0")
    )]
    pub fn set_represented_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITitlebar.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macCatalyst 18.0")
    )]
    pub fn new(main: MainThread) -> UiTitlebar {
        main.never()
    }
}

/// `UIKit.UIToolTipConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIToolTipConfiguration", main_actor)
)]
pub struct UiToolTipConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolTipConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolTipConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIToolTipConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolTipConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolTipConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
