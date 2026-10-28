// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiEvent {
    /// `UIKit.UIEvent.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> UiEventEventType {
        match self.absent {}
    }

    /// `UIKit.UIEvent.subtype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtype"))]
    pub fn subtype(&self) -> UiEventEventSubtype {
        match self.absent {}
    }

    /// `UIKit.UIEvent.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIEvent.modifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierFlags"))]
    pub fn modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIEvent.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> UiEventButtonMask {
        match self.absent {}
    }

    /// `UIKit.UIEvent.coalescedTouches(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "coalescedTouches(for:)"))]
    pub fn coalesced_touches(&self, touch: &UiTouch) -> Option<Vec<UiTouch>> {
        let _ = touch;
        match self.absent {}
    }

    /// `UIKit.UIEvent.predictedTouches(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "predictedTouches(for:)"))]
    pub fn predicted_touches(&self, touch: &UiTouch) -> Option<Vec<UiTouch>> {
        let _ = touch;
        match self.absent {}
    }

    /// `UIKit.UIEvent.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiEvent {
        main.never()
    }
}

/// `UIKit.UIEventAttribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIEventAttribution", main_actor)
)]
pub struct UiEventAttribution {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEventAttribution {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEventAttribution {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIEventAttribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEventAttribution> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEventAttribution) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiEventAttribution {
    /// `UIKit.UIEventAttribution.sourceIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceIdentifier"))]
    pub fn source_identifier(&self) -> u8 {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.destinationURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "destinationURL"))]
    pub fn destination_url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.reportEndpoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reportEndpoint"))]
    pub fn report_endpoint(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.sourceDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceDescription"))]
    pub fn source_description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.purchaser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purchaser"))]
    pub fn purchaser(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.init(sourceIdentifier:destinationURL:sourceDescription:purchaser:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(sourceIdentifier:destinationURL:sourceDescription:purchaser:)"
        )
    )]
    pub fn with_source_identifier_destination_url_source_description_purchaser(
        main: MainThread,
        source_identifier: u8,
        destination_url: &Url,
        source_description: &str,
        purchaser: &str,
    ) -> UiEventAttribution {
        let _ = (
            source_identifier,
            destination_url,
            source_description,
            purchaser,
        );
        main.never()
    }
}

/// `UIKit.UIEventAttributionView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIEventAttributionView", main_actor)
)]
pub struct UiEventAttributionView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEventAttributionView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEventAttributionView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIEventAttributionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEventAttributionView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEventAttributionView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiEventAttributionView {
    /// `UIKit.UIEventAttributionView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiEventAttributionView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIEventAttributionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiEventAttributionView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIEventAttributionView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiEventAttributionView {
        main.never()
    }
}
