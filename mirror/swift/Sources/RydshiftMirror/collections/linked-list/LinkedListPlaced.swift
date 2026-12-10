// A linked list in a place both sides of a call reach, where the other side holds its elements
// otherwise: a view of the original whose every change is made the original's too as it ends, and
// which holds the original's elements again as a change of the original ends (`Placing.swift`).

extension LinkedList {
    /// The list as the other side of a call holds it, where both reach it as one place: a view each
    /// of whose changes, each element made back by `back`, is made this list's too, and which holds
    /// this one's elements made `toward` again as a change of this one ends, in its own nodes where
    /// it holds as many, so a place it lent reaches the same element.
    public func placed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> LinkedList<Other> {
        if let source = placing?.source as? LinkedList<Other> { return source }
        let writing = Placing(source: self) { [self] (changed: LinkedList<Other>) in
            hold(changed, back)
            wrote()
        }
        let made = LinkedList<Other>(placing: writing)
        made.hold(self, toward)
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            made.hold(self, toward)
            made.viewers?.refresh()
            return true
        }
        return made
    }

    /// Holds `other`'s elements, each made by `each`: in its own nodes where it holds as many, and
    /// in new ones otherwise.
    func hold<Other>(_ other: LinkedList<Other>, _ each: (Other) -> Held) {
        if len == other.len {
            var node = head
            var theirs = other.head
            while let held = node, let given = theirs {
                held.element = each(given.element)
                node = held.next
                theirs = given.next
            }
            return
        }
        (head, tail, len) = (nil, nil, 0)
        var theirs = other.head
        while let given = theirs {
            let made = Node(each(given.element), prev: tail, next: nil)
            if let last = tail { last.next = made } else { head = made }
            tail = made
            len += 1
            theirs = given.next
        }
    }

    /// What ends each change: a view makes it its source's, and a source makes each of its live
    /// views hold what it holds again.
    func wrote() {
        placing?.written(self)
        viewers?.refresh()
    }

    /// The live views of this source, made as the first view is.
    var viewing: Viewers {
        if let viewers { return viewers }
        let made = Viewers()
        viewers = made
        return made
    }
}
