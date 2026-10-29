// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextViewDelegate`, which a type conforms to through an adapter: `AnyUiTextViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextViewDelegate"))]
pub trait UiTextViewDelegate: Sized + 'static {
    /// `UIKit.UITextViewDelegate.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    fn scroll_view_did_change_adjusted_content_inset(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDecelerating(_:)")
    )]
    fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidEndDragging(_:willDecelerate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDragging(_:willDecelerate:)")
    )]
    fn scroll_view_did_end_dragging(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        decelerate: bool,
    ) {
        let _ = (scroll_view, decelerate);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidScroll(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScroll(_:)")
    )]
    fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScrollToTop(_:)")
    )]
    fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scrollViewDidZoom(_:)"))]
    fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewShouldScrollToTop(_:)")
    )]
    fn scroll_view_should_scroll_to_top(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) -> bool {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDecelerating(_:)")
    )]
    fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDragging(_:)")
    )]
    fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.scrollViewWillBeginZooming(_:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginZooming(_:with:)")
    )]
    fn scroll_view_will_begin_zooming(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        view: Option<UiView>,
    ) {
        let _ = (scroll_view, view);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewDidBeginEditing(_:)")
    )]
    fn text_view_did_begin_editing(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "textViewDidChange(_:)"))]
    fn text_view_did_change(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewDidChangeSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewDidChangeSelection(_:)")
    )]
    fn text_view_did_change_selection(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewDidEndEditing(_:)")
    )]
    fn text_view_did_end_editing(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:menuConfigurationFor:defaultMenu:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:menuConfigurationFor:defaultMenu:)")
    )]
    fn text_view_menu_configuration_for_default_menu(
        &self,
        main: MainThread,
        text_view: UiTextView,
        text_item: UiTextItem,
        default_menu: UiMenu,
    ) -> Option<UiTextItemMenuConfiguration> {
        let _ = (text_view, text_item, default_menu);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:primaryActionFor:defaultAction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:primaryActionFor:defaultAction:)")
    )]
    fn text_view_primary_action_for_default_action(
        &self,
        main: MainThread,
        text_view: UiTextView,
        text_item: UiTextItem,
        default_action: UiAction,
    ) -> Option<UiAction> {
        let _ = (text_view, text_item, default_action);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewShouldBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewShouldBeginEditing(_:)")
    )]
    fn text_view_should_begin_editing(&self, main: MainThread, text_view: UiTextView) -> bool {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewShouldEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewShouldEndEditing(_:)")
    )]
    fn text_view_should_end_editing(&self, main: MainThread, text_view: UiTextView) -> bool {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:textItemMenuWillDisplayFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:textItemMenuWillDisplayFor:animator:)")
    )]
    fn text_view_text_item_menu_will_display_for_animator(
        &self,
        main: MainThread,
        text_view: UiTextView,
        text_item: UiTextItem,
        animator: AnyUiContextMenuInteractionAnimating,
    ) {
        let _ = (text_view, text_item, animator);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:textItemMenuWillEndFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:textItemMenuWillEndFor:animator:)")
    )]
    fn text_view_text_item_menu_will_end_for_animator(
        &self,
        main: MainThread,
        text_view: UiTextView,
        text_item: UiTextItem,
        animator: AnyUiContextMenuInteractionAnimating,
    ) {
        let _ = (text_view, text_item, animator);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:willDismissEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:willDismissEditMenuWith:)")
    )]
    fn text_view_will_dismiss_edit_menu_with(
        &self,
        main: MainThread,
        text_view: UiTextView,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_view, animator);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:willPresentEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:willPresentEditMenuWith:)")
    )]
    fn text_view_will_present_edit_menu_with(
        &self,
        main: MainThread,
        text_view: UiTextView,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_view, animator);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewWritingToolsDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewWritingToolsDidEnd(_:)")
    )]
    fn text_view_writing_tools_did_end(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textView(_:writingToolsIgnoredRangesInEnclosingRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textView(_:writingToolsIgnoredRangesInEnclosingRange:)"
        )
    )]
    fn text_view_writing_tools_ignored_ranges_in_enclosing_range(
        &self,
        main: MainThread,
        text_view: UiTextView,
        enclosing_range: NsRange,
    ) -> Vec<NsValue> {
        let _ = (text_view, enclosing_range);
        main.never()
    }

    /// `UIKit.UITextViewDelegate.textViewWritingToolsWillBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewWritingToolsWillBegin(_:)")
    )]
    fn text_view_writing_tools_will_begin(&self, main: MainThread, text_view: UiTextView) {
        let _ = text_view;
        main.never()
    }

    /// `UIKit.UITextViewDelegate.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "viewForZooming(in:)"))]
    fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        main.never()
    }
}
