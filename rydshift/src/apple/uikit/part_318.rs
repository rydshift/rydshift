// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.findNext(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findNext(_:)"))]
    pub fn find_next(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.findPrevious(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findPrevious(_:)"))]
    pub fn find_previous(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.useSelectionForFind(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "useSelectionForFind(_:)"))]
    pub fn use_selection_for_find(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.printContent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printContent(_:)"))]
    pub fn print_content(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.rename(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rename(_:)"))]
    pub fn rename(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.duplicate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "duplicate(_:)"))]
    pub fn duplicate(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.move(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(_:)"))]
    pub fn move_(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.export(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "export(_:)"))]
    pub fn export(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleSidebar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSidebar(_:)"))]
    pub fn toggle_sidebar(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleInspector(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "toggleInspector(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn toggle_inspector(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.performClose(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performClose(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn perform_close(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.showWritingTools(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "showWritingTools(_:)",
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn show_writing_tools(&self, since: SinceIos18_2Catalyst18_2, sender: &NsObject) {
        let _ = (since, sender);
        match self.absent {}
    }
}

/// `any UIKit.UIResponderStandardEditActions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIResponderStandardEditActions", main_actor)
)]
pub struct AnyUiResponderStandardEditActions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiResponderStandardEditActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiResponderStandardEditActions {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiResponderStandardEditActions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiResponderStandardEditActions {
    /// An object that conforms to `UIKit.UIResponderStandardEditActions` by `value`'s impl of `UiResponderStandardEditActions`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiResponderStandardEditActions>(
        main: MainThread,
        value: T,
    ) -> AnyUiResponderStandardEditActions {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIResponderStandardEditActions`, which a type conforms to through an adapter: `AnyUiResponderStandardEditActions::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIResponderStandardEditActions")
)]
pub trait UiResponderStandardEditActions: Sized + 'static {}

/// `UIKit.UIReturnKeyType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIReturnKeyType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiReturnKeyType(pub isize);

impl UiReturnKeyType {
    /// `UIKit.UIReturnKeyType.default`.
    pub const DEFAULT: UiReturnKeyType = UiReturnKeyType(0);

    /// `UIKit.UIReturnKeyType.go`.
    pub const GO: UiReturnKeyType = UiReturnKeyType(1);

    /// `UIKit.UIReturnKeyType.google`.
    pub const GOOGLE: UiReturnKeyType = UiReturnKeyType(2);

    /// `UIKit.UIReturnKeyType.join`.
    pub const JOIN: UiReturnKeyType = UiReturnKeyType(3);

    /// `UIKit.UIReturnKeyType.next`.
    pub const NEXT: UiReturnKeyType = UiReturnKeyType(4);

    /// `UIKit.UIReturnKeyType.route`.
    pub const ROUTE: UiReturnKeyType = UiReturnKeyType(5);

    /// `UIKit.UIReturnKeyType.search`.
    pub const SEARCH: UiReturnKeyType = UiReturnKeyType(6);

    /// `UIKit.UIReturnKeyType.send`.
    pub const SEND: UiReturnKeyType = UiReturnKeyType(7);

    /// `UIKit.UIReturnKeyType.yahoo`.
    pub const YAHOO: UiReturnKeyType = UiReturnKeyType(8);

    /// `UIKit.UIReturnKeyType.done`.
    pub const DONE: UiReturnKeyType = UiReturnKeyType(9);

    /// `UIKit.UIReturnKeyType.emergencyCall`.
    pub const EMERGENCY_CALL: UiReturnKeyType = UiReturnKeyType(10);

    /// `UIKit.UIReturnKeyType.continue`.
    pub const CONTINUE: UiReturnKeyType = UiReturnKeyType(11);
}
