// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiCollectionViewDelegate {
    /// An object that conforms to `UIKit.UICollectionViewDelegate` by `value`'s impl of `UiCollectionViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDelegate {
        let _ = value;
        main.never()
    }
}
