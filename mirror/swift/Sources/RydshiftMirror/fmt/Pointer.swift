extension Formatter {
    /// `fmt::Pointer` of an address: its lowercase hex after `0x`, which `#` zero-pads to the
    /// width of a `usize` and its prefix unless a width is given.
    public func pointer(_ address: Swift.UInt) throws(Panic) -> FmtResult {
        let (wasAlternate, wasZeroPad, oldWidth) = (alternate, zeroPad, width)
        defer { (alternate, zeroPad, width) = (wasAlternate, wasZeroPad, oldWidth) }
        if alternate {
            zeroPad = true
            if width == nil { width = Swift.UInt.bitWidth / 4 + 2 }
        }
        alternate = true
        return try Integer<Swift.UInt>.LowerHex.fmt(address, self)
    }
}
