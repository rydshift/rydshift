/// A standard iterator the runtime holds as a class of its own, which an exchange through its base
/// class reaches: it swaps what its class holds with another of its class, so its own methods and
/// its `Debug` read what it took.
protocol PreciselyExchanged: AnyObject {
    /// Swaps what it holds with `other` where that is of its class, and says whether it was.
    func swapPrecisely(with other: AnyObject) -> Swift.Bool
}

extension Elements: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? Elements<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension MapIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? MapIter<Source, Item> else { return false }
        swap(with: other)
        return true
    }
}

extension FilterIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? FilterIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension FilterMapIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? FilterMapIter<Source, Item> else { return false }
        swap(with: other)
        return true
    }
}

extension EnumerateIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? EnumerateIter<Source> else { return false }
        swap(with: other)
        return true
    }
}

extension TakeIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? TakeIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension SkipIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? SkipIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension TakeWhileIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? TakeWhileIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension SkipWhileIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? SkipWhileIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension RevIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? RevIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension FuseIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? FuseIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension InspectIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? InspectIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension StepByIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? StepByIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension Repeat: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? Repeat<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension RepeatN: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? RepeatN<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension ChainIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? ChainIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension ZipIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? ZipIter<Left, Right> else { return false }
        swap(with: other)
        return true
    }
}

extension CopiedIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? CopiedIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension ClonedIter: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? ClonedIter<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension Peekable: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? Peekable<Item> else { return false }
        swap(with: other)
        return true
    }
}

extension Chars: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? Chars else { return false }
        swap(with: other)
        return true
    }
}

extension CharIndices: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? CharIndices else { return false }
        swap(with: other)
        return true
    }
}

extension CharEscapeDebug: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? CharEscapeDebug else { return false }
        swap(with: other)
        return true
    }
}

extension StrEscapeDebug: PreciselyExchanged {
    func swapPrecisely(with other: AnyObject) -> Swift.Bool {
        guard let other = other as? StrEscapeDebug else { return false }
        swap(with: other)
        return true
    }
}
