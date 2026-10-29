// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIViewImplicitlyAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewImplicitlyAnimating", main_actor)
)]
pub struct AnyUiViewImplicitlyAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewImplicitlyAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewImplicitlyAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewImplicitlyAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIView.Invalidations.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Configuration")
)]
pub struct UiViewInvalidationsConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsConfiguration {
    /// `UIKit.UIView.Invalidations.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsConfiguration {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Configuration.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Constraints`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Constraints")
)]
pub struct UiViewInvalidationsConstraints {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsConstraints {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsConstraints {
    /// `UIKit.UIView.Invalidations.Constraints.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsConstraints {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Constraints.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Display`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Display")
)]
pub struct UiViewInvalidationsDisplay {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsDisplay {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsDisplay {
    /// `UIKit.UIView.Invalidations.Display.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsDisplay {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Display.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.IntrinsicContentSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.IntrinsicContentSize")
)]
pub struct UiViewInvalidationsIntrinsicContentSize {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsIntrinsicContentSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsIntrinsicContentSize {
    /// `UIKit.UIView.Invalidations.IntrinsicContentSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsIntrinsicContentSize {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.IntrinsicContentSize.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Layout")
)]
pub struct UiViewInvalidationsLayout {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsLayout {
    /// `UIKit.UIView.Invalidations.Layout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsLayout {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Layout.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.KeyframeAnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.KeyframeAnimationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewKeyframeAnimationOptions(pub usize);

impl std::ops::BitOr for UiViewKeyframeAnimationOptions {
    type Output = UiViewKeyframeAnimationOptions;

    fn bitor(self, other: UiViewKeyframeAnimationOptions) -> UiViewKeyframeAnimationOptions {
        UiViewKeyframeAnimationOptions(self.0 | other.0)
    }
}
