// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UICollectionViewDelegateFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDelegateFlowLayout", main_actor)
)]
pub struct AnyUiCollectionViewDelegateFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDelegateFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDelegateFlowLayout {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDelegateFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDelegateFlowLayout {
    /// An object that conforms to `UIKit.UICollectionViewDelegateFlowLayout` by `value`'s impl of `UiCollectionViewDelegateFlowLayout`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDelegateFlowLayout>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDelegateFlowLayout {
        let _ = value;
        main.never()
    }
}
