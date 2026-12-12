import Testing

@testable import RydshiftMirror

/// `mem::swap` through two references, of which either, both or neither is of an object the
/// runtime changes in place.
struct MutRefTests {
    private final class Holder {
        var held: Vec<Swift.UInt8>

        init(_ held: Vec<Swift.UInt8>) {
            self.held = held
        }

        var place: MutRef<Vec<Swift.UInt8>> {
            MutRef(get: { self.held }, set: { self.held = $0 })
        }
    }

    private func vector(_ element: Swift.UInt8) -> Vec<Swift.UInt8> {
        Vec(elements: [element], growth: VecGrowth(size: 1, align: 1))
    }

    private func lent(_ object: Vec<Swift.UInt8>) -> MutRef<Vec<Swift.UInt8>> {
        lentObject(object) { object.replace(with: $0) }
    }

    @Test func swapsAPlaceWithAnObject() {
        let holder = Holder(vector(1))
        let object = vector(2)
        holder.place.swap(with: lent(object))
        #expect(holder.held.elements == [2])
        #expect(object.elements == [1])
        #expect(holder.held !== object)
    }

    @Test func swapsAnObjectWithAPlace() {
        let holder = Holder(vector(1))
        let object = vector(2)
        lent(object).swap(with: holder.place)
        #expect(holder.held.elements == [2])
        #expect(object.elements == [1])
        #expect(holder.held !== object)
    }

    @Test func swapsTwoObjects() {
        let left = vector(1)
        let right = vector(2)
        lent(left).swap(with: lent(right))
        #expect(left.elements == [2])
        #expect(right.elements == [1])
    }

    @Test func swapsTwoPlaces() {
        let left = Holder(vector(1))
        let right = Holder(vector(2))
        left.place.swap(with: right.place)
        #expect(left.held.elements == [2])
        #expect(right.held.elements == [1])
        #expect(left.held !== right.held)
    }
}
