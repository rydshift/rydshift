/// A shared reference an island gives back to a value the call lent it behind one, in a crate that
/// reads addresses: the writer notes where it writes each reference the program has the place of
/// (`IslandCodecs.heldValue`), the island writes after its answer where in the answer each it gives
/// back lies and where in the arguments its value was read (`rydshift_island`'s
/// `wire/lent_values.rs`), and the answer reads the program's own reference there.
extension Island {
    /// `writer`, of a call whose answer may give back a shared reference to a value it lends: it
    /// notes where it writes each.
    public static func givingLentValues(_ writer: IslandWriter) -> IslandWriter {
        var giving = writer
        giving.lentValues = [:]
        return giving
    }
}
