// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TypesettingLanguage {
    /// `SwiftUICore.TypesettingLanguage.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> TypesettingLanguage {
        platform.never()
    }

    /// `SwiftUICore.TypesettingLanguage.explicit(_:)`.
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

/// `SwiftUI.UIHostingControllerSizingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UIHostingControllerSizingOptions",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct UiHostingControllerSizingOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiHostingControllerSizingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiHostingControllerSizingOptions {
    /// `SwiftUI.UIHostingControllerSizingOptions.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiHostingControllerSizingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.preferredContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "preferredContentSize",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn preferred_content_size(platform: Platform) -> UiHostingControllerSizingOptions {
        platform.never()
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.intrinsicContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "intrinsicContentSize",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn intrinsic_content_size(platform: Platform) -> UiHostingControllerSizingOptions {
        platform.never()
    }
}

/// `SwiftUICore.UnevenRoundedRectangle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.UnevenRoundedRectangle")
)]
pub struct UnevenRoundedRectangle {
    pub(crate) absent: Absent,
}

impl Clone for UnevenRoundedRectangle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnevenRoundedRectangle {
    /// `SwiftUICore.UnevenRoundedRectangle.cornerRadii`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadii"))]
    pub fn corner_radii(&self) -> RectangleCornerRadii {
        match self.absent {}
    }

    /// Sets `SwiftUICore.UnevenRoundedRectangle.cornerRadii`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadii", set))]
    pub fn set_corner_radii(&mut self, value: &RectangleCornerRadii) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.UnevenRoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> RoundedCornerStyle {
        match self.absent {}
    }

    /// Sets `SwiftUICore.UnevenRoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: RoundedCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.UnevenRoundedRectangle.init(cornerRadii:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cornerRadii:style:)"))]
    pub fn with_corner_radii_style(
        platform: Platform,
        corner_radii: &RectangleCornerRadii,
        style: RoundedCornerStyle,
    ) -> UnevenRoundedRectangle {
        let _ = (corner_radii, style);
        platform.never()
    }

    /// `SwiftUICore.UnevenRoundedRectangle.init(topLeadingRadius:bottomLeadingRadius:bottomTrailingRadius:topTrailingRadius:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(topLeadingRadius:bottomLeadingRadius:bottomTrailingRadius:topTrailingRadius:style:)"
        )
    )]
    pub fn with_top_leading_radius_bottom_leading_radius_bottom_trailing_radius_top_trailing_radius_style(
        platform: Platform,
        top_leading_radius: f64,
        bottom_leading_radius: f64,
        bottom_trailing_radius: f64,
        top_trailing_radius: f64,
        style: RoundedCornerStyle,
    ) -> UnevenRoundedRectangle {
        let _ = (
            top_leading_radius,
            bottom_leading_radius,
            bottom_trailing_radius,
            top_trailing_radius,
            style,
        );
        platform.never()
    }

    /// `SwiftUICore.UnevenRoundedRectangle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }
}
