// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewControllerColumn {
    /// `UIKit.UISplitViewController.Column.primary`.
    pub const PRIMARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(0);

    /// `UIKit.UISplitViewController.Column.supplementary`.
    pub const SUPPLEMENTARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(1);

    /// `UIKit.UISplitViewController.Column.secondary`.
    pub const SECONDARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(2);

    /// `UIKit.UISplitViewController.Column.compact`.
    pub const COMPACT: UiSplitViewControllerColumn = UiSplitViewControllerColumn(3);

    /// `UIKit.UISplitViewController.Column.inspector`.
    pub const INSPECTOR: UiSplitViewControllerColumn = UiSplitViewControllerColumn(4);
}

/// `any UIKit.UISplitViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISplitViewControllerDelegate", main_actor)
)]
pub struct AnyUiSplitViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSplitViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSplitViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSplitViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSplitViewControllerDelegate {
    /// An object that conforms to `UIKit.UISplitViewControllerDelegate` by `value`'s impl of `UiSplitViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSplitViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSplitViewControllerDelegate {
        let _ = value;
        main.never()
    }
}
