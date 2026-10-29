// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSCollectionViewDelegateFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewDelegateFlowLayout")
)]
pub struct AnyNsCollectionViewDelegateFlowLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewDelegateFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegateFlowLayout {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewDelegateFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegateFlowLayout {
    /// An object that conforms to `AppKit.NSCollectionViewDelegateFlowLayout` by `value`'s impl of `NsCollectionViewDelegateFlowLayout`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCollectionViewDelegateFlowLayout>(
        main: MainThread,
        value: T,
    ) -> AnyNsCollectionViewDelegateFlowLayout {
        let _ = value;
        main.never()
    }
}
