// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSwitch {
    /// `UIKit.UISwitch.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiSwitchStyle {
        match self.absent {}
    }

    /// `UIKit.UISwitch.preferredStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStyle"))]
    pub fn preferred_style(&self) -> UiSwitchStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.preferredStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStyle", set))]
    pub fn set_preferred_style(&self, value: UiSwitchStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn"))]
    pub fn is_on(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn", set))]
    pub fn set_is_on(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSwitch {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISwitch.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSwitch> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISwitch.setOn(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setOn(_:animated:)"))]
    pub fn set_on(&self, on: bool, animated: bool) {
        let _ = (on, animated);
        match self.absent {}
    }

    /// `UIKit.UISwitch.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSwitch {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISwitch.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSwitch {
        main.never()
    }
}

/// `UIKit.UISwitch.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UISwitch.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSwitchStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "checkbox"))]
    Checkbox,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sliding"))]
    Sliding,
}

/// `UIKit.UISymbolEffectCompletionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISymbolEffectCompletionContext")
)]
pub struct UiSymbolEffectCompletionContext {
    pub(crate) absent: Absent,
}

impl Clone for UiSymbolEffectCompletionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSymbolEffectCompletionContext {
    /// `UIKit.UISymbolEffectCompletionContext.isFinished`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinished", main_actor))]
    pub fn is_finished(&self, main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UITab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITab", main_actor))]
pub struct UiTab {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}
