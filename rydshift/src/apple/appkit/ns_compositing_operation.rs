// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCompositingOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCompositingOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCompositingOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clear"))]
    Clear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "copy"))]
    Copy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceOver"))]
    SourceOver,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceIn"))]
    SourceIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceOut"))]
    SourceOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sourceAtop"))]
    SourceAtop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOver"))]
    DestinationOver,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationIn"))]
    DestinationIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationOut"))]
    DestinationOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destinationAtop"))]
    DestinationAtop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "xor"))]
    Xor,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusDarker"))]
    PlusDarker,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plusLighter"))]
    PlusLighter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiply"))]
    Multiply,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "darken"))]
    Darken,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lighten"))]
    Lighten,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorDodge"))]
    ColorDodge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorBurn"))]
    ColorBurn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "softLight"))]
    SoftLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hardLight"))]
    HardLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "difference"))]
    Difference,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "exclusion"))]
    Exclusion,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hue"))]
    Hue,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saturation"))]
    Saturation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "color"))]
    Color,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "luminosity"))]
    Luminosity,
}

/// `AppKit.NSControl`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSControl", main_actor))]
pub struct NsControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsControl {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsControl {
    /// `AppKit.NSControl.invalidateIntrinsicContentSize(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateIntrinsicContentSize(for:)")
    )]
    pub fn invalidate_intrinsic_content_size(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsControl {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsControl> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSControl.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.ignoresMultiClick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMultiClick"))]
    pub fn ignores_multi_click(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.ignoresMultiClick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMultiClick", set))]
    pub fn set_ignores_multi_click(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }
}
