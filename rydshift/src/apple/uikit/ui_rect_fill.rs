// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIRectFill(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "UIKit.UIRectFill(_:)"))]
pub fn ui_rect_fill(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `UIKit.UIRectFillUsingBlendMode(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIRectFillUsingBlendMode(_:_:)")
)]
pub fn ui_rect_fill_using_blend_mode(platform: Platform, rect: CgRect, blend_mode: CgBlendMode) {
    let _ = (rect, blend_mode);
    platform.never()
}

/// `UIKit.UIRectFrame(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "UIKit.UIRectFrame(_:)"))]
pub fn ui_rect_frame(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `UIKit.UIRectFrameUsingBlendMode(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIRectFrameUsingBlendMode(_:_:)")
)]
pub fn ui_rect_frame_using_blend_mode(platform: Platform, rect: CgRect, blend_mode: CgBlendMode) {
    let _ = (rect, blend_mode);
    platform.never()
}

/// `UIKit.UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(_:)")
)]
pub fn ui_video_at_path_is_compatible_with_saved_photos_album(
    platform: Platform,
    video_path: &str,
) -> bool {
    let _ = video_path;
    platform.never()
}
