// Replays rustc's layouts of the types `layout_oracle` writes: each line's recipe composed by the
// runtime (`slice/sort/layout/`) must give rustc's size and alignment, and the sizes of an option
// and of an option of an option of the type, which follow from its niche.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import RydshiftMirror

/// A primitive's layout, by the recipe's name for it.
let leaves: [Substring: RustLayout] = [
    "u8": RustLayout(size: 1, align: 1), "i8": RustLayout(size: 1, align: 1),
    "u16": RustLayout(size: 2, align: 2), "i16": RustLayout(size: 2, align: 2),
    "u32": RustLayout(size: 4, align: 4), "i32": RustLayout(size: 4, align: 4),
    "u64": RustLayout(size: 8, align: 8), "i64": RustLayout(size: 8, align: 8),
    "u128": RustLayout(size: 16, align: 16), "i128": RustLayout(size: 16, align: 16),
    "usize": RustLayout(size: 8, align: 8), "isize": RustLayout(size: 8, align: 8),
    "f32": RustLayout(size: 4, align: 4), "f64": RustLayout(size: 8, align: 8),
    "bool": RustLayout(size: 1, align: 1, niche: LayoutNiche(offset: 0, bytes: 1, start: 0, end: 1)),
    "char": RustLayout(size: 4, align: 4, niche: LayoutNiche(offset: 0, bytes: 4, start: 0, end: 0x10_FFFF)),
    "unit": RustLayout(size: 0, align: 1),
    "ref": RustLayout(size: 8, align: 8, niche: LayoutNiche(offset: 0, bytes: 8, start: 1, end: UInt128(UInt64.max))),
    "box": RustLayout(size: 8, align: 8, niche: LayoutNiche(offset: 0, bytes: 8, start: 1, end: UInt128(UInt64.max))),
    "nz8": RustLayout(size: 1, align: 1, niche: LayoutNiche(offset: 0, bytes: 1, start: 1, end: 0xff)),
    "nz32": RustLayout(size: 4, align: 4, niche: LayoutNiche(offset: 0, bytes: 4, start: 1, end: 0xffff_ffff)),
    "nz64": RustLayout(size: 8, align: 8, niche: LayoutNiche(offset: 0, bytes: 8, start: 1, end: UInt128(UInt64.max))),
    "never": RustLayout.never,
]

/// A recipe read from its text, one character at a time.
struct Recipe {
    let text: [Character]
    var position = 0

    init(_ text: Substring) {
        self.text = Array(text)
    }

    mutating func peek() -> Character? {
        position < text.count ? text[position] : nil
    }

    mutating func expect(_ character: Character) -> Bool {
        guard peek() == character else { return false }
        position += 1
        return true
    }

    /// The characters up to any of `stops`.
    mutating func word(until stops: Set<Character>) -> String {
        var word = ""
        while let next = peek(), !stops.contains(next) {
            word.append(next)
            position += 1
        }
        return word
    }

    /// The types of a list up to `close`, each separated by `separator`.
    mutating func list(until close: Character) -> [RustLayout]? {
        var parts: [RustLayout] = []
        if expect(close) { return parts }
        while true {
            guard let part = layout() else { return nil }
            parts.append(part)
            if expect(close) { return parts }
            guard expect(",") else { return nil }
        }
    }

    /// A `repr` from its flags: `c`, `p<pack>`, `a<align>`, `i:<integer>`.
    func repr(_ flags: String) -> LayoutRepr? {
        var cRepr = false
        var pack: Int?
        var align: Int?
        var int: (integer: LayoutInteger, signed: Bool)?
        for flag in flags.split(separator: "+") {
            if flag == "c" {
                cRepr = true
            } else if flag.hasPrefix("p") {
                pack = Int(flag.dropFirst())
            } else if flag.hasPrefix("a") {
                align = Int(flag.dropFirst())
            } else if flag.hasPrefix("i:") {
                let name = flag.dropFirst(2)
                guard let bits = Int(name.dropFirst()), let integer = LayoutInteger(rawValue: bits / 8)
                else { return nil }
                int = (integer, name.hasPrefix("i"))
            } else {
                return nil
            }
        }
        return LayoutRepr(cRepr: cRepr, int: int, pack: pack, align: align)
    }

    mutating func layout() -> RustLayout? {
        if expect("(") { return list(until: ")").map { (parts: [RustLayout]) in
            RustLayout.univariant(parts, .rust, maybeUnsized: !parts.isEmpty)
        } }
        if expect("[") {
            guard let element = layout(), expect(";") else { return nil }
            guard let count = Int(word(until: ["]"])), expect("]") else { return nil }
            return RustLayout.array(element, count)
        }
        if expect("S") {
            guard expect("{"), let repr = repr(word(until: ["|"])), expect("|"),
                let fields = list(until: "}")
            else { return nil }
            return RustLayout.univariant(fields, repr, maybeUnsized: false)
        }
        if expect("E") {
            guard expect("{"), let repr = repr(word(until: ["|"])), expect("|") else { return nil }
            var variants: [[RustLayout]] = []
            var discriminants: [UInt128] = []
            let bytes = repr.int?.integer.bytes ?? 8
            while true {
                var discriminant = Int128(variants.count)
                if expect("=") {
                    guard let value = Int128(word(until: [":"])), expect(":") else { return nil }
                    discriminant = value
                }
                let mask = bytes >= 16 ? UInt128.max : (UInt128(1) << (bytes * 8)) &- 1
                discriminants.append(UInt128(bitPattern: discriminant) & mask)
                var fields: [RustLayout] = []
                if peek() != ";" && peek() != "}" {
                    while true {
                        guard let field = layout() else { return nil }
                        fields.append(field)
                        if !expect(",") { break }
                    }
                }
                variants.append(fields)
                if expect("}") { break }
                guard expect(";") else { return nil }
            }
            return RustLayout.enumeration(variants, discriminants: discriminants, repr)
        }
        return leaves[Substring(word(until: [",", ")", "]", ";", "}"]))]
    }
}

/// An option of `layout`, as `Option` is an enum of a variant of nothing and one of it.
func option(_ layout: RustLayout) -> RustLayout {
    RustLayout.enumeration([[], [layout]], discriminants: [0, 1], .rust)
}

var cases = 0
var failures = 0
while let line = readLine() {
    let columns = line.split(separator: "\t")
    guard columns.count == 5, let size = Int(columns[1]), let align = Int(columns[2]),
        let optionSize = Int(columns[3]), let doubleSize = Int(columns[4])
    else {
        print("unreadable line: \(line)")
        exit(2)
    }
    cases += 1
    var recipe = Recipe(columns[0])
    guard let composed = recipe.layout(), recipe.position == recipe.text.count else {
        failures += 1
        print("unparsed recipe: \(columns[0])")
        continue
    }
    let optioned = option(composed)
    let expected = [size, align, optionSize, doubleSize]
    let actual = [composed.size, composed.align, optioned.size, option(optioned).size]
    if expected != actual {
        failures += 1
        if failures <= 20 {
            print("\(columns[0]): rustc \(expected), runtime \(actual)")
        }
    }
}
print("layouts: \(cases - failures) of \(cases) agree")
exit(failures == 0 ? 0 : 1)
