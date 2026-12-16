// A standard iterator the runtime holds as a class of its own exchanges what it holds in place:
// a `&mut` of it is the object, which keeps its identity, and its old contents leave as an object
// of its class, which its own methods and its `Debug` read as that class.

extension Iter {
    /// Exchanges what every iterator holds with `other`, where the two are other objects.
    func swapHeld(with other: Iter<Item>) {
        Swift.swap(&exchange, &other.exchange)
        Swift.swap(&dropItem, &other.dropItem)
        Swift.swap(&closureDrop, &other.closureDrop)
    }
}

extension Elements {
    public func replace(with other: Elements<Item>) -> Elements<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: Elements<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&elements, &other.elements)
        Swift.swap(&reading, &other.reading)
        Swift.swap(&front, &other.front)
        Swift.swap(&back, &other.back)
        Swift.swap(&buffer, &other.buffer)
        Swift.swap(&direct, &other.direct)
        Swift.swap(&dequeBuffer, &other.dequeBuffer)
        Swift.swap(&dequeHead, &other.dequeHead)
    }
}

extension MapIter {
    public func replace(with other: MapIter<Source, Item>) -> MapIter<Source, Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: MapIter<Source, Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&mapper, &other.mapper)
        Swift.swap(&trackedMapper, &other.trackedMapper)
        Swift.swap(&remaking, &other.remaking)
        Swift.swap(&located, &other.located)
    }
}

extension FilterIter {
    public func replace(with other: FilterIter<Item>) -> FilterIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: FilterIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&predicate, &other.predicate)
        Swift.swap(&located, &other.located)
        Swift.swap(&remaking, &other.remaking)
    }
}

extension FilterMapIter {
    public func replace(with other: FilterMapIter<Source, Item>) -> FilterMapIter<Source, Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: FilterMapIter<Source, Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&mapper, &other.mapper)
        Swift.swap(&located, &other.located)
        Swift.swap(&remaking, &other.remaking)
    }
}

extension EnumerateIter {
    public func replace(with other: EnumerateIter<Source>) -> EnumerateIter<Source> {
        swap(with: other)
        return other
    }

    public func swap(with other: EnumerateIter<Source>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&counted, &other.counted)
    }
}

extension TakeIter {
    public func replace(with other: TakeIter<Item>) -> TakeIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: TakeIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&remaining, &other.remaining)
    }
}

extension SkipIter {
    public func replace(with other: SkipIter<Item>) -> SkipIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: SkipIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&skipping, &other.skipping)
    }
}

extension TakeWhileIter {
    public func replace(with other: TakeWhileIter<Item>) -> TakeWhileIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: TakeWhileIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&predicate, &other.predicate)
        Swift.swap(&located, &other.located)
        Swift.swap(&remaking, &other.remaking)
        Swift.swap(&finished, &other.finished)
    }
}

extension SkipWhileIter {
    public func replace(with other: SkipWhileIter<Item>) -> SkipWhileIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: SkipWhileIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&predicate, &other.predicate)
        Swift.swap(&located, &other.located)
        Swift.swap(&remaking, &other.remaking)
        Swift.swap(&skipped, &other.skipped)
    }
}

extension RevIter {
    public func replace(with other: RevIter<Item>) -> RevIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: RevIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
    }
}

extension FuseIter {
    public func replace(with other: FuseIter<Item>) -> FuseIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: FuseIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&trusted, &other.trusted)
        Swift.swap(&reading, &other.reading)
        Swift.swap(&effects, &other.effects)
        Swift.swap(&keeps, &other.keeps)
    }
}

extension InspectIter {
    public func replace(with other: InspectIter<Item>) -> InspectIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: InspectIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&inspector, &other.inspector)
        Swift.swap(&located, &other.located)
        Swift.swap(&remaking, &other.remaking)
    }
}

extension StepByIter {
    public func replace(with other: StepByIter<Item>) -> StepByIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: StepByIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&stepMinusOne, &other.stepMinusOne)
        Swift.swap(&firstTake, &other.firstTake)
    }
}

extension Repeat {
    public func replace(with other: Repeat<Item>) -> Repeat<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: Repeat<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&value, &other.value)
        Swift.swap(&clone, &other.clone)
        Swift.swap(&reached, &other.reached)
    }
}

extension RepeatN {
    public func replace(with other: RepeatN<Item>) -> RepeatN<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: RepeatN<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&value, &other.value)
        Swift.swap(&remaining, &other.remaining)
        Swift.swap(&clone, &other.clone)
    }
}

extension ChainIter {
    public func replace(with other: ChainIter<Item>) -> ChainIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: ChainIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&first, &other.first)
        Swift.swap(&second, &other.second)
        Swift.swap(&trusted, &other.trusted)
    }
}

extension ZipIter {
    public func replace(with other: ZipIter<Left, Right>) -> ZipIter<Left, Right> {
        swap(with: other)
        return other
    }

    public func swap(with other: ZipIter<Left, Right>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&left, &other.left)
        Swift.swap(&right, &other.right)
        Swift.swap(&index, &other.index)
        Swift.swap(&length, &other.length)
        Swift.swap(&positional, &other.positional)
    }
}

extension CopiedIter {
    public func replace(with other: CopiedIter<Item>) -> CopiedIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: CopiedIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
    }
}

extension ClonedIter {
    public func replace(with other: ClonedIter<Item>) -> ClonedIter<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: ClonedIter<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&mapped, &other.mapped)
    }
}

extension Peekable {
    public func replace(with other: Peekable<Item>) -> Peekable<Item> {
        swap(with: other)
        return other
    }

    public func swap(with other: Peekable<Item>) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&source, &other.source)
        Swift.swap(&peeked, &other.peeked)
    }
}

extension Chars {
    public func replace(with other: Chars) -> Chars {
        swap(with: other)
        return other
    }

    public func swap(with other: Chars) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&bytes, &other.bytes)
        Swift.swap(&front, &other.front)
        Swift.swap(&back, &other.back)
    }
}

extension CharIndices {
    public func replace(with other: CharIndices) -> CharIndices {
        swap(with: other)
        return other
    }

    public func swap(with other: CharIndices) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&frontOffset, &other.frontOffset)
        Swift.swap(&chars, &other.chars)
    }
}

extension CharEscapeDebug {
    public func replace(with other: CharEscapeDebug) -> CharEscapeDebug {
        swap(with: other)
        return other
    }

    public func swap(with other: CharEscapeDebug) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&written, &other.written)
        Swift.swap(&front, &other.front)
    }
}

extension StrEscapeDebug {
    public func replace(with other: StrEscapeDebug) -> StrEscapeDebug {
        swap(with: other)
        return other
    }

    public func swap(with other: StrEscapeDebug) {
        if self === other { return }
        swapHeld(with: other)
        Swift.swap(&chars, &other.chars)
        Swift.swap(&front, &other.front)
    }
}
