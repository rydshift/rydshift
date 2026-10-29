// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFontPickerViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiFontPickerViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFontPickerViewControllerDelegate")
)]
pub trait UiFontPickerViewControllerDelegate: Sized + 'static {
    /// `UIKit.UIFontPickerViewControllerDelegate.fontPickerViewControllerDidCancel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "fontPickerViewControllerDidCancel(_:)")
    )]
    fn font_picker_view_controller_did_cancel(
        &self,
        main: MainThread,
        view_controller: UiFontPickerViewController,
    ) {
        let _ = view_controller;
        main.never()
    }

    /// `UIKit.UIFontPickerViewControllerDelegate.fontPickerViewControllerDidPickFont(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "fontPickerViewControllerDidPickFont(_:)")
    )]
    fn font_picker_view_controller_did_pick_font(
        &self,
        main: MainThread,
        view_controller: UiFontPickerViewController,
    ) {
        let _ = view_controller;
        main.never()
    }
}

/// `UIKit.UIFont.TextStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIFont.TextStyle"))]
pub struct UiFontTextStyle {
    pub(crate) absent: Absent,
}

impl Clone for UiFontTextStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontTextStyle {
    /// `UIKit.UIFont.TextStyle.metrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "metrics"))]
    pub fn metrics(&self) -> UiFontMetrics {
        match self.absent {}
    }

    /// `UIKit.UIFont.TextStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontTextStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.largeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "largeTitle"))]
    pub fn large_title(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.extraLargeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraLargeTitle"))]
    pub fn extra_large_title(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.extraLargeTitle2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraLargeTitle2"))]
    pub fn extra_large_title2(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title1"))]
    pub fn title1(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title2"))]
    pub fn title2(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title3"))]
    pub fn title3(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.headline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headline"))]
    pub fn headline(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.subheadline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subheadline"))]
    pub fn subheadline(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }
}

impl UiFontTextStyle {
    /// `UIKit.UIFont.TextStyle.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "body"))]
    pub fn body(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.callout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callout"))]
    pub fn callout(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.footnote`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "footnote"))]
    pub fn footnote(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.caption1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption1"))]
    pub fn caption1(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.caption2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption2"))]
    pub fn caption2(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }
}

/// `UIKit.UIFont.Weight`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIFont.Weight"))]
pub struct UiFontWeight {
    pub(crate) absent: Absent,
}

impl Clone for UiFontWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
