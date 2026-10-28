// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchTextField {
    /// `UIKit.UISearchTextField.allowsDeletingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDeletingTokens"))]
    pub fn allows_deleting_tokens(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.allowsDeletingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDeletingTokens", set))]
    pub fn set_allows_deleting_tokens(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.allowsCopyingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCopyingTokens"))]
    pub fn allows_copying_tokens(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.allowsCopyingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCopyingTokens", set))]
    pub fn set_allows_copying_tokens(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSearchTextField {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISearchTextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchTextField> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchTextField.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSearchTextField {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISearchTextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchTextField {
        main.never()
    }
}

/// `UIKit.UISearchToken`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchToken", main_actor)
)]
pub struct UiSearchToken {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchToken {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchToken {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchToken`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchToken> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchToken) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchToken {
    /// `UIKit.UISearchToken.init(icon:text:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(icon:text:)"))]
    pub fn with_icon_text(main: MainThread, icon: Option<&UiImage>, text: &str) -> UiSearchToken {
        let _ = (icon, text);
        main.never()
    }
}

/// `UIKit.UISegmentedControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISegmentedControl", main_actor)
)]
pub struct UiSegmentedControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSegmentedControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSegmentedControl {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UISegmentedControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSegmentedControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSegmentedControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}
