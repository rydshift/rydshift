// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSheetPresentationController {
    /// Sets `UIKit.UISheetPresentationController.prefersScrollingExpandsWhenScrolledToEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersScrollingExpandsWhenScrolledToEdge", set)
    )]
    pub fn set_prefers_scrolling_expands_when_scrolled_to_edge(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.animateChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "animateChanges(_:)", callback = "during")
    )]
    pub fn animate_changes(&self, changes: Box<dyn FnMut()>) {
        let _ = changes;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.init(presentedViewController:presenting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(presentedViewController:presenting:)")
    )]
    pub fn with_presented_view_controller_presenting(
        main: MainThread,
        presented_view_controller: &UiViewController,
        presenting_view_controller: Option<&UiViewController>,
    ) -> UiSheetPresentationController {
        let _ = (presented_view_controller, presenting_view_controller);
        main.never()
    }

    /// `UIKit.UISheetPresentationController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSheetPresentationController {
        main.never()
    }
}

/// `any UIKit.UISheetPresentationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISheetPresentationControllerDelegate", main_actor)
)]
pub struct AnyUiSheetPresentationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSheetPresentationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSheetPresentationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSheetPresentationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSheetPresentationControllerDelegate {
    /// An object that conforms to `UIKit.UISheetPresentationControllerDelegate` by `value`'s impl of `UiSheetPresentationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSheetPresentationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSheetPresentationControllerDelegate {
        let _ = value;
        main.never()
    }
}
