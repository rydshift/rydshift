// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCoder {
    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_cg_vector(&self, vector: CgVector, key: &str) {
        let _ = (vector, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_cg_affine_transform(&self, transform: CgAffineTransform, key: &str) {
        let _ = (transform, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ui_edge_insets(&self, insets: UiEdgeInsets, key: &str) {
        let _ = (insets, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ns_directional_edge_insets(
        &self,
        insets: NsDirectionalEdgeInsets,
        key: &str,
    ) {
        let _ = (insets, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ui_offset(&self, offset: UiOffset, key: &str) {
        let _ = (offset, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGPoint(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGPoint(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_point(&self, key: &str) -> CgPoint {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGVector(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGVector(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_vector(&self, key: &str) -> CgVector {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGSize(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGSize(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_size(&self, key: &str) -> CgSize {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGRect(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGRect(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_rect(&self, key: &str) -> CgRect {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGAffineTransform(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGAffineTransform(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_affine_transform(&self, key: &str) -> CgAffineTransform {
        let _ = key;
        match self.absent {}
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.decodeUIEdgeInsets(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeUIEdgeInsets(forKey:)", module = "UIKit")
    )]
    pub fn decode_ui_edge_insets(&self, key: &str) -> UiEdgeInsets {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeDirectionalEdgeInsets(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeDirectionalEdgeInsets(forKey:)", module = "UIKit")
    )]
    pub fn decode_directional_edge_insets(&self, key: &str) -> NsDirectionalEdgeInsets {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeUIOffset(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeUIOffset(forKey:)", module = "UIKit")
    )]
    pub fn decode_ui_offset(&self, key: &str) -> UiOffset {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_cg_point(platform: Platform, point: CgPoint) -> String {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_cg_vector(platform: Platform, vector: CgVector) -> String {
        let _ = vector;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_cg_size(platform: Platform, size: CgSize) -> String {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_cg_rect(platform: Platform, rect: CgRect) -> String {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_cg_affine_transform(
        platform: Platform,
        transform: CgAffineTransform,
    ) -> String {
        let _ = transform;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_ui_edge_insets(platform: Platform, insets: UiEdgeInsets) -> String {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_ns_directional_edge_insets(
        platform: Platform,
        insets: NsDirectionalEdgeInsets,
    ) -> String {
        let _ = insets;
        platform.never()
    }
}
