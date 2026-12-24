/// The part of what a call lent an island that a shared reference it gives back is to: the place the
/// path of parts leads to, found by the codecs it was written with, and where it lies, by the
/// program's own layout of each type on the way (`rydshift_ir::island::lent_layouts`).

/// A shared reference a call lends: what the program holds, its type's name, the place its parts are
/// found from, and where that lies.
struct IslandLentValue {
    let reference: Any
    let kind: Swift.String
    let place: IslandPlace
    let lying: () -> PlaceAddress?
}

/// Where the parts of a type lie: a part's by how many bytes into what holds it it is, and its type's
/// position among the layouts, which one past them all is of none.
public enum IslandLentLayout {
    /// Each variant's fields: those of a struct or a tuple are its only one's.
    case fields([[(offset: Swift.UInt, layout: Swift.Int)]])
    /// Elements of a row, in the value itself, or `apart` from it.
    case elements(Swift.Int, ElementRow, apart: Swift.Bool)
    case boxed(Swift.Int)
    /// What a collection holds: a map's key and value, or the one type of its elements.
    case collection([Swift.Int], IslandLentRow)
}

/// How what a value holds apart from itself lies.
public enum IslandLentRow {
    case row(ElementRow)
    case entries(EntryRow)
    case nodes(NodeRow)
    /// A linked list's element, how many bytes into its node.
    case payload(Swift.UInt)
}

/// The layouts of the types a call lends, each named by its type at the same position.
public struct IslandLentLayouts {
    let kinds: [Swift.String]
    let layouts: [IslandLentLayout]

    public init(_ kinds: [Swift.String], _ layouts: [IslandLentLayout]) {
        self.kinds = kinds
        self.layouts = layouts
    }

    subscript(_ position: Swift.Int?) -> IslandLentLayout? {
        guard let position, layouts.indices.contains(position) else { return nil }
        return layouts[position]
    }
}

/// What a reference may be to: its type's position among the layouts, its place in the program's
/// value, and where that lies where it is known.
struct IslandFoundPart {
    let layout: Swift.Int?
    let place: IslandPlace
    let lying: PlaceAddress?

    /// This, then what it holds where it is a box, and what that holds in turn.
    func unboxed(_ layouts: IslandLentLayouts) -> [IslandFoundPart] {
        var held = [self]
        var current = self
        while case .boxed(let inner)? = layouts[current.layout], let parts = current.place.parts, let through = parts.through {
            current = IslandFoundPart(layout: inner, place: through(current.place), lying: parts.boxed?(current.place))
            held.append(current)
        }
        return held
    }

    /// The part at `step`, where the codecs find it.
    func part(_ step: Swift.Int, _ layouts: IslandLentLayouts) -> IslandFoundPart? {
        guard let part = place.parts?.part?(place, step) else { return nil }
        switch layouts[layout] {
        case .fields(let variants)? where variants.indices.contains(part.variant) && variants[part.variant].indices.contains(step):
            let field = variants[part.variant][step]
            return IslandFoundPart(layout: field.layout, place: part, lying: lying?.at(field.offset))
        case .elements(let element, let row, apart: true)?:
            return IslandFoundPart(layout: element, place: part, lying: place.parts?.element?(place, step, .row(row)))
        case .elements(let element, let row, apart: false)?:
            return IslandFoundPart(layout: element, place: part, lying: lying?.at(Swift.UInt(step) &* row.size))
        case .collection(let held, let row)?:
            // What builds a hash table's hashers comes first, and each key before its value.
            var position = step
            if case .entries = row { position -= 1 }
            let layout = held.count == 2 ? held[position & 1] : held.first
            return IslandFoundPart(layout: layout, place: part, lying: place.parts?.element?(place, step, row))
        case .fields, .boxed, nil:
            return IslandFoundPart(layout: nil, place: part, lying: nil)
        }
    }
}

extension IslandLentValue {
    /// What `path` leads to in the value, then what that holds where it is a box, which the island's
    /// path to what it holds is the same as: none where the codecs do not find it.
    func parts(_ path: [Swift.Int], _ layouts: IslandLentLayouts) -> [IslandFoundPart] {
        var found = IslandFoundPart(layout: layouts.kinds.firstIndex(of: kind), place: place, lying: lying())
        for step in path {
            guard let next = found.unboxed(layouts).last?.part(step, layouts) else { return [] }
            found = next
        }
        return found.unboxed(layouts)
    }
}
