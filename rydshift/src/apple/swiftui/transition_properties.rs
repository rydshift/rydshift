// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.TransitionProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TransitionProperties")
)]
pub struct TransitionProperties {
    pub(crate) absent: Absent,
}

impl Clone for TransitionProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TransitionProperties {
    /// `SwiftUI.TransitionProperties.init(hasMotion:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(hasMotion:)"))]
    pub fn with_has_motion(platform: Platform, has_motion: bool) -> TransitionProperties {
        let _ = has_motion;
        platform.never()
    }

    /// `SwiftUI.TransitionProperties.hasMotion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasMotion"))]
    pub fn has_motion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.TransitionProperties.hasMotion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasMotion", set))]
    pub fn set_has_motion(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.TupleView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TupleView"))]
pub struct TupleView<T> {
    pub(crate) absent: Absent,
    t: PhantomData<T>,
}

impl<T> Clone for TupleView<T> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.t;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.TupleView` to `SwiftUI.View`.
impl<T> View for TupleView<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.t);
        main.never::<SomeView>()
    }
}

impl<T> TupleView<T> {
    /// `SwiftUI.TupleView.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> T
    where
        T: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.TupleView.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: T)
    where
        T: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.TupleView.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: T) -> TupleView<T>
    where
        T: Copy,
    {
        let _ = value;
        platform.never()
    }
}

/// `SwiftUI.TypesettingLanguage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TypesettingLanguage")
)]
pub struct TypesettingLanguage {
    pub(crate) absent: Absent,
}

impl Clone for TypesettingLanguage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TypesettingLanguage {
    /// `SwiftUI.TypesettingLanguage.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> TypesettingLanguage {
        platform.never()
    }

    /// `SwiftUI.TypesettingLanguage.explicit(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "explicit(_:)"))]
    pub fn explicit(platform: Platform, language: &LocaleLanguage) -> TypesettingLanguage {
        let _ = language;
        platform.never()
    }
}

/// `SwiftUI.UIGestureRecognizerRepresentableCoordinateSpaceConverter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UIGestureRecognizerRepresentableCoordinateSpaceConverter",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct UiGestureRecognizerRepresentableCoordinateSpaceConverter {
    pub(crate) absent: Absent,
}

impl Clone for UiGestureRecognizerRepresentableCoordinateSpaceConverter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGestureRecognizerRepresentableCoordinateSpaceConverter {
    /// `SwiftUI.UIGestureRecognizerRepresentableCoordinateSpaceConverter.localLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localLocation", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn local_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `SwiftUI.UIGestureRecognizerRepresentableCoordinateSpaceConverter.localVelocity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localVelocity", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn local_velocity(&self) -> Option<CgPoint> {
        match self.absent {}
    }

    /// `SwiftUI.UIGestureRecognizerRepresentableCoordinateSpaceConverter.localTranslation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "localTranslation",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn local_translation(&self) -> Option<CgPoint> {
        match self.absent {}
    }
}

/// `SwiftUI.UIHostingConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UIHostingConfiguration",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct UiHostingConfiguration<Content: View, Background: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
    background: PhantomData<Background>,
}

impl<Content: View, Background: View> Clone for UiHostingConfiguration<Content, Background> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.content, self.background);
        match self.absent {}
    }
}
