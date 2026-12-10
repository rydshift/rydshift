// The provided methods of the iterator traits a call through a bound reaches an impl's own of by
// its witness's requirement, in the convention the back end lowers a trait's method in: generic at
// the method's own type parameters and the witness of each bound the trait declares it with, then
// handed the glue of each own type parameter, the glue of what each own bound gives that nothing
// pins, and the caller's location. A witness says which of
// them its impl writes its own of; the call runs the standard library's where it writes none, so
// the default of a requirement is never reached.

/// A provided method an impl may write its own of, as `owns` names it.
public enum OwnedProvided: Sendable {
    case advanceBy
    case stepBy
    case chain
    case zip
    case intersperse
    case intersperseWith
    case map
    case filter
    case filterMap
    case enumerate
    case peekable
    case skipWhile
    case takeWhile
    case mapWhile
    case skip
    case take
    case scan
    case flatMap
    case flatten
    case fuse
    case inspect
    case byRef
    case collect
    case collectInto
    case tryCollect
    case partition
    case partitionInPlace
    case isPartitioned
    case rposition
    case max
    case min
    case maxByKey
    case minByKey
    case rev
    case unzip
    case copied
    case cloned
    case cycle
    case arrayChunks
    case sum
    case product
    case cmp
    case cmpBy
    case partialCmp
    case partialCmpBy
    case eq
    case eqBy
    case ne
    case lt
    case le
    case gt
    case ge
    case isSorted
    case isSortedBy
    case isSortedByKey
    case advanceBackBy
    case rfind
    case isEmpty
}

/// Where a call reaches a requirement whose impl writes no own of it, which `owns` rules out.
func unmetProvided(_ method: OwnedProvided) -> Never {
    fatalError("the provided method \(method) of an impl that writes no own of it")
}

public protocol IteratorProvidedWitness {
    associatedtype Value
    associatedtype Item

    /// Whether the impl writes its own of `method`.
    static func owns(_ method: OwnedProvided) -> Swift.Bool

    static func advanceBy(_ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> RustResult<(), Swift.UInt>

    static func stepBy(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> StepByIter<Item>

    static func chain<Output, Witness2: IntoIteratorWitness, DropU: DropGlue, DropIntoIter2: DropGlue>(_ param0: Value, _ param1: Output, _ witness2: Witness2.Type, _ dropU: DropU.Type, _ dropIntoIter2: DropIntoIter2.Type, _ caller: Location) throws(Panic) -> ChainIter<Item> where Witness2.Value == Output, Witness2.Item == Item, DropU.Value == Output, DropIntoIter2.Value == Witness2.IntoIter

    static func zip<Output, Witness2: IntoIteratorWitness, DropU: DropGlue, DropIntoIter2: DropGlue, DropItem2: DropGlue>(_ param0: Value, _ param1: Output, _ witness2: Witness2.Type, _ dropU: DropU.Type, _ dropIntoIter2: DropIntoIter2.Type, _ dropItem2: DropItem2.Type, _ caller: Location) throws(Panic) -> ZipIter<Item, Witness2.Item> where Witness2.Value == Output, DropU.Value == Output, DropIntoIter2.Value == Witness2.IntoIter, DropItem2.Value == Witness2.Item

    static func intersperse<Witness1: CloneWitness>(_ param0: Value, _ param1: Item, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Item> where Witness1.Value == Item

    static func intersperseWith(_ param0: Value, _ param1: Owning<Location, Location, Item>, _ caller: Location) throws(Panic) -> Iter<Item>

    static func map<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> MapIter<Item, Mapped> where DropB.Value == Mapped

    static func filter(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> FilterIter<Item>

    static func filterMap<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Optional<Mapped>>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> FilterMapIter<Item, Mapped> where DropB.Value == Mapped

    static func enumerate(_ param0: Value, _ caller: Location) throws(Panic) -> EnumerateIter<Item>

    static func peekable(_ param0: Value, _ caller: Location) throws(Panic) -> Peekable<Item>

    static func skipWhile(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> SkipWhileIter<Item>

    static func takeWhile(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> TakeWhileIter<Item>

    static func mapWhile<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Optional<Mapped>>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Iter<Mapped> where DropB.Value == Mapped

    static func skip(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> SkipIter<Item>

    static func take(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> TakeIter<Item>

    static func scan<St, Mapped, DropSt: DropGlue, DropB: DropGlue>(_ param0: Value, _ param1: St, _ param2: Owning<MutRef<St>, Item, Location, Location, Swift.Optional<Mapped>>, _ dropSt: DropSt.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Iter<Mapped> where DropSt.Value == St, DropB.Value == Mapped

    static func flatMap<Output, Witness3: IntoIteratorWitness, DropU: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Output>, _ witness3: Witness3.Type, _ dropU: DropU.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Iter<Witness3.Item> where Witness3.Value == Output, DropU.Value == Output, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item

    static func flatten<Witness1: IntoIteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Witness1.Item> where Witness1.Value == Item

    static func fuse(_ param0: Value, _ caller: Location) throws(Panic) -> FuseIter<Item>

    static func inspect(_ param0: Value, _ param1: Owning<Item, Location, Location, ()>, _ caller: Location) throws(Panic) -> InspectIter<Item>

    static func byRef(_ param0: MutRef<Value>, _ caller: Location) throws(Panic) -> MutRef<Value>

    static func collect<Collected, Witness1: FromIteratorWitness, DropB: DropGlue>(_ param0: Value, _ witness1: Witness1.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Collected where Witness1.Value == Collected, Witness1.Item == Item, DropB.Value == Collected

    static func collectInto<Failure, Witness1: ExtendWitness, DropE: DropGlue>(_ param0: Value, _ param1: MutRef<Failure>, _ witness1: Witness1.Type, _ dropE: DropE.Type, _ caller: Location) throws(Panic) -> MutRef<Failure> where Witness1.Value == Failure, Witness1.Item == Item, DropE.Value == Failure

    static func tryCollect<Collected, Witness2: TryWitness, Witness3: ResidualWitness, Witness4: FromIteratorWitness, DropB: DropGlue>(_ param0: MutRef<Value>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Witness3.TryType where Witness2.Value == Item, Witness3.Value == Witness2.Residual, Witness3.Output == Collected, Witness4.Value == Collected, Witness4.Item == Witness2.Output, DropB.Value == Collected

    static func partition<Mapped, Witness3: DefaultWitness, Witness4: ExtendWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> (Mapped, Mapped) where Witness3.Value == Mapped, Witness4.Value == Mapped, Witness4.Item == Item, DropB.Value == Mapped

    static func partitionInPlace<Element, Witness3: DoubleEndedIteratorWitness, Witness4: IteratorWitness, DropT: DropGlue>(_ param0: Value, _ param1: Owning<Element, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropT: DropT.Type, _ caller: Location) throws(Panic) -> Swift.UInt where Witness3.Value == Value, Witness3.Bound0 == Witness4, Witness4.Value == Value, Witness4.Item == Item, DropT.Value == Element

    static func isPartitioned(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Bool

    static func rposition<Witness3: ExactSizeIteratorWitness, Witness4: IteratorWitness, Witness5: DoubleEndedIteratorWitness>(_ param0: MutRef<Value>, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Swift.UInt> where Witness3.Value == Value, Witness3.Bound0 == Witness4, Witness4.Value == Value, Witness4.Item == Item, Witness5.Value == Value, Witness5.Bound0 == Witness4

    static func max<Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item

    static func min<Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item

    static func maxByKey<Mapped, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Mapped, Witness3.Value == Mapped, Witness3.Other == Mapped, Witness4.Value == Mapped, Witness4.Other == Mapped, DropB.Value == Mapped

    static func minByKey<Mapped, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Mapped, Witness3.Value == Mapped, Witness3.Other == Mapped, Witness4.Value == Mapped, Witness4.Other == Mapped, DropB.Value == Mapped

    static func rev<Witness1: DoubleEndedIteratorWitness, Witness2: IteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ caller: Location) throws(Panic) -> RevIter<Witness2.Item> where Witness1.Value == Value, Witness1.Bound0 == Witness2, Witness2.Value == Value, Witness2.Item == Item

    static func unzip<Left, Right, FromA, FromB, Witness4: DefaultWitness, Witness5: ExtendWitness, Witness6: DefaultWitness, Witness7: ExtendWitness, Witness9: IteratorWitness, DropA: DropGlue, DropB: DropGlue, DropFromA: DropGlue, DropFromB: DropGlue>(_ param0: Value, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ witness6: Witness6.Type, _ witness7: Witness7.Type, _ witness9: Witness9.Type, _ dropA: DropA.Type, _ dropB: DropB.Type, _ dropFromA: DropFromA.Type, _ dropFromB: DropFromB.Type, _ caller: Location) throws(Panic) -> (FromA, FromB) where Witness4.Value == FromA, Witness5.Value == FromA, Witness5.Item == Left, Witness6.Value == FromB, Witness7.Value == FromB, Witness7.Item == Right, Witness9.Value == Value, Witness9.Item == Item, DropA.Value == Left, DropB.Value == Right, DropFromA.Value == FromA, DropFromB.Value == FromB

    static func copied<Element, Witness1: CopyWitness, Witness2: CloneWitness, Witness4: IteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> CopiedIter<Element> where Witness1.Value == Element, Witness2.Value == Element, Witness4.Value == Value, Witness4.Item == Item

    static func cloned<Element, Witness1: CloneWitness, Witness3: IteratorWitness, DropT: DropGlue>(_ param0: Value, _ witness1: Witness1.Type, _ witness3: Witness3.Type, _ dropT: DropT.Type, _ caller: Location) throws(Panic) -> ClonedIter<Element> where Witness1.Value == Element, Witness3.Value == Value, Witness3.Item == Item, DropT.Value == Element

    static func cycle<Witness1: CloneWitness>(_ param0: Value, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Item> where Witness1.Value == Value

    static func arrayChunks<ConstN: ConstValue>(_ param0: Value, _ count: ConstN.Type, _ caller: Location) throws(Panic) -> Iter<Swift.Array<Item>> where ConstN.Value == Swift.UInt

    static func sum<Sum, Witness2: SumWitness, DropS: DropGlue>(_ param0: Value, _ witness2: Witness2.Type, _ dropS: DropS.Type, _ caller: Location) throws(Panic) -> Sum where Witness2.Value == Sum, Witness2.Item == Item, DropS.Value == Sum

    static func product<Product, Witness2: ProductWitness, DropP: DropGlue>(_ param0: Value, _ witness2: Witness2.Type, _ dropP: DropP.Type, _ caller: Location) throws(Panic) -> Product where Witness2.Value == Product, Witness2.Item == Item, DropP.Value == Product

    static func cmp<Iterable, Witness1: IntoIteratorWitness, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ caller: Location) throws(Panic) -> Ordering where Witness1.Value == Iterable, Witness1.Item == Item, Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter

    static func cmpBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Ordering>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Ordering where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item

    static func partialCmp<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Ordering> where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func partialCmpBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Swift.Optional<Ordering>>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Ordering> where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item

    static func eq<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func eqBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item

    static func ne<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func lt<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func le<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func gt<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func ge<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item

    static func isSorted<Witness2: PartialOrdWitness, Witness3: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness2.Value == Item, Witness2.Other == Item, Witness3.Value == Item, Witness3.Other == Item

    static func isSortedBy(_ param0: Value, _ param1: Owning<Item, Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Bool

    static func isSortedByKey<Key, Witness4: PartialOrdWitness, Witness5: PartialEqWitness, DropK: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Key>, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ dropK: DropK.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness4.Value == Key, Witness4.Other == Key, Witness5.Value == Key, Witness5.Other == Key, DropK.Value == Key
}

extension IteratorProvidedWitness {
    public static func owns(_ method: OwnedProvided) -> Swift.Bool { false }

    public static func advanceBy(_ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> RustResult<(), Swift.UInt> {
        unmetProvided(.advanceBy)
    }

    public static func stepBy(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> StepByIter<Item> {
        unmetProvided(.stepBy)
    }

    public static func chain<Output, Witness2: IntoIteratorWitness, DropU: DropGlue, DropIntoIter2: DropGlue>(_ param0: Value, _ param1: Output, _ witness2: Witness2.Type, _ dropU: DropU.Type, _ dropIntoIter2: DropIntoIter2.Type, _ caller: Location) throws(Panic) -> ChainIter<Item> where Witness2.Value == Output, Witness2.Item == Item, DropU.Value == Output, DropIntoIter2.Value == Witness2.IntoIter {
        unmetProvided(.chain)
    }

    public static func zip<Output, Witness2: IntoIteratorWitness, DropU: DropGlue, DropIntoIter2: DropGlue, DropItem2: DropGlue>(_ param0: Value, _ param1: Output, _ witness2: Witness2.Type, _ dropU: DropU.Type, _ dropIntoIter2: DropIntoIter2.Type, _ dropItem2: DropItem2.Type, _ caller: Location) throws(Panic) -> ZipIter<Item, Witness2.Item> where Witness2.Value == Output, DropU.Value == Output, DropIntoIter2.Value == Witness2.IntoIter, DropItem2.Value == Witness2.Item {
        unmetProvided(.zip)
    }

    public static func intersperse<Witness1: CloneWitness>(_ param0: Value, _ param1: Item, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Item> where Witness1.Value == Item {
        unmetProvided(.intersperse)
    }

    public static func intersperseWith(_ param0: Value, _ param1: Owning<Location, Location, Item>, _ caller: Location) throws(Panic) -> Iter<Item> {
        unmetProvided(.intersperseWith)
    }

    public static func map<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> MapIter<Item, Mapped> where DropB.Value == Mapped {
        unmetProvided(.map)
    }

    public static func filter(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> FilterIter<Item> {
        unmetProvided(.filter)
    }

    public static func filterMap<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Optional<Mapped>>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> FilterMapIter<Item, Mapped> where DropB.Value == Mapped {
        unmetProvided(.filterMap)
    }

    public static func enumerate(_ param0: Value, _ caller: Location) throws(Panic) -> EnumerateIter<Item> {
        unmetProvided(.enumerate)
    }

    public static func peekable(_ param0: Value, _ caller: Location) throws(Panic) -> Peekable<Item> {
        unmetProvided(.peekable)
    }

    public static func skipWhile(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> SkipWhileIter<Item> {
        unmetProvided(.skipWhile)
    }

    public static func takeWhile(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> TakeWhileIter<Item> {
        unmetProvided(.takeWhile)
    }

    public static func mapWhile<Mapped, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Optional<Mapped>>, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Iter<Mapped> where DropB.Value == Mapped {
        unmetProvided(.mapWhile)
    }

    public static func skip(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> SkipIter<Item> {
        unmetProvided(.skip)
    }

    public static func take(_ param0: Value, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> TakeIter<Item> {
        unmetProvided(.take)
    }

    public static func scan<St, Mapped, DropSt: DropGlue, DropB: DropGlue>(_ param0: Value, _ param1: St, _ param2: Owning<MutRef<St>, Item, Location, Location, Swift.Optional<Mapped>>, _ dropSt: DropSt.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Iter<Mapped> where DropSt.Value == St, DropB.Value == Mapped {
        unmetProvided(.scan)
    }

    public static func flatMap<Output, Witness3: IntoIteratorWitness, DropU: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Output>, _ witness3: Witness3.Type, _ dropU: DropU.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Iter<Witness3.Item> where Witness3.Value == Output, DropU.Value == Output, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item {
        unmetProvided(.flatMap)
    }

    public static func flatten<Witness1: IntoIteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Witness1.Item> where Witness1.Value == Item {
        unmetProvided(.flatten)
    }

    public static func fuse(_ param0: Value, _ caller: Location) throws(Panic) -> FuseIter<Item> {
        unmetProvided(.fuse)
    }

    public static func inspect(_ param0: Value, _ param1: Owning<Item, Location, Location, ()>, _ caller: Location) throws(Panic) -> InspectIter<Item> {
        unmetProvided(.inspect)
    }

    public static func byRef(_ param0: MutRef<Value>, _ caller: Location) throws(Panic) -> MutRef<Value> {
        unmetProvided(.byRef)
    }

    public static func collect<Collected, Witness1: FromIteratorWitness, DropB: DropGlue>(_ param0: Value, _ witness1: Witness1.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Collected where Witness1.Value == Collected, Witness1.Item == Item, DropB.Value == Collected {
        unmetProvided(.collect)
    }

    public static func collectInto<Failure, Witness1: ExtendWitness, DropE: DropGlue>(_ param0: Value, _ param1: MutRef<Failure>, _ witness1: Witness1.Type, _ dropE: DropE.Type, _ caller: Location) throws(Panic) -> MutRef<Failure> where Witness1.Value == Failure, Witness1.Item == Item, DropE.Value == Failure {
        unmetProvided(.collectInto)
    }

    public static func tryCollect<Collected, Witness2: TryWitness, Witness3: ResidualWitness, Witness4: FromIteratorWitness, DropB: DropGlue>(_ param0: MutRef<Value>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Witness3.TryType where Witness2.Value == Item, Witness3.Value == Witness2.Residual, Witness3.Output == Collected, Witness4.Value == Collected, Witness4.Item == Witness2.Output, DropB.Value == Collected {
        unmetProvided(.tryCollect)
    }

    public static func partition<Mapped, Witness3: DefaultWitness, Witness4: ExtendWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> (Mapped, Mapped) where Witness3.Value == Mapped, Witness4.Value == Mapped, Witness4.Item == Item, DropB.Value == Mapped {
        unmetProvided(.partition)
    }

    public static func partitionInPlace<Element, Witness3: DoubleEndedIteratorWitness, Witness4: IteratorWitness, DropT: DropGlue>(_ param0: Value, _ param1: Owning<Element, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropT: DropT.Type, _ caller: Location) throws(Panic) -> Swift.UInt where Witness3.Value == Value, Witness3.Bound0 == Witness4, Witness4.Value == Value, Witness4.Item == Item, DropT.Value == Element {
        unmetProvided(.partitionInPlace)
    }

    public static func isPartitioned(_ param0: Value, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Bool {
        unmetProvided(.isPartitioned)
    }

    public static func rposition<Witness3: ExactSizeIteratorWitness, Witness4: IteratorWitness, Witness5: DoubleEndedIteratorWitness>(_ param0: MutRef<Value>, _ param1: Owning<Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Swift.UInt> where Witness3.Value == Value, Witness3.Bound0 == Witness4, Witness4.Value == Value, Witness4.Item == Item, Witness5.Value == Value, Witness5.Bound0 == Witness4 {
        unmetProvided(.rposition)
    }

    public static func max<Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item {
        unmetProvided(.max)
    }

    public static func min<Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item {
        unmetProvided(.min)
    }

    public static func maxByKey<Mapped, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Mapped, Witness3.Value == Mapped, Witness3.Other == Mapped, Witness4.Value == Mapped, Witness4.Other == Mapped, DropB.Value == Mapped {
        unmetProvided(.maxByKey)
    }

    public static func minByKey<Mapped, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropB: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Mapped>, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropB: DropB.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Item> where Witness2.Value == Mapped, Witness3.Value == Mapped, Witness3.Other == Mapped, Witness4.Value == Mapped, Witness4.Other == Mapped, DropB.Value == Mapped {
        unmetProvided(.minByKey)
    }

    public static func rev<Witness1: DoubleEndedIteratorWitness, Witness2: IteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ caller: Location) throws(Panic) -> RevIter<Witness2.Item> where Witness1.Value == Value, Witness1.Bound0 == Witness2, Witness2.Value == Value, Witness2.Item == Item {
        unmetProvided(.rev)
    }

    public static func unzip<Left, Right, FromA, FromB, Witness4: DefaultWitness, Witness5: ExtendWitness, Witness6: DefaultWitness, Witness7: ExtendWitness, Witness9: IteratorWitness, DropA: DropGlue, DropB: DropGlue, DropFromA: DropGlue, DropFromB: DropGlue>(_ param0: Value, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ witness6: Witness6.Type, _ witness7: Witness7.Type, _ witness9: Witness9.Type, _ dropA: DropA.Type, _ dropB: DropB.Type, _ dropFromA: DropFromA.Type, _ dropFromB: DropFromB.Type, _ caller: Location) throws(Panic) -> (FromA, FromB) where Witness4.Value == FromA, Witness5.Value == FromA, Witness5.Item == Left, Witness6.Value == FromB, Witness7.Value == FromB, Witness7.Item == Right, Witness9.Value == Value, Witness9.Item == Item, DropA.Value == Left, DropB.Value == Right, DropFromA.Value == FromA, DropFromB.Value == FromB {
        unmetProvided(.unzip)
    }

    public static func copied<Element, Witness1: CopyWitness, Witness2: CloneWitness, Witness4: IteratorWitness>(_ param0: Value, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness4: Witness4.Type, _ caller: Location) throws(Panic) -> CopiedIter<Element> where Witness1.Value == Element, Witness2.Value == Element, Witness4.Value == Value, Witness4.Item == Item {
        unmetProvided(.copied)
    }

    public static func cloned<Element, Witness1: CloneWitness, Witness3: IteratorWitness, DropT: DropGlue>(_ param0: Value, _ witness1: Witness1.Type, _ witness3: Witness3.Type, _ dropT: DropT.Type, _ caller: Location) throws(Panic) -> ClonedIter<Element> where Witness1.Value == Element, Witness3.Value == Value, Witness3.Item == Item, DropT.Value == Element {
        unmetProvided(.cloned)
    }

    public static func cycle<Witness1: CloneWitness>(_ param0: Value, _ witness1: Witness1.Type, _ caller: Location) throws(Panic) -> Iter<Item> where Witness1.Value == Value {
        unmetProvided(.cycle)
    }

    public static func arrayChunks<ConstN: ConstValue>(_ param0: Value, _ count: ConstN.Type, _ caller: Location) throws(Panic) -> Iter<Swift.Array<Item>> where ConstN.Value == Swift.UInt {
        unmetProvided(.arrayChunks)
    }

    public static func sum<Sum, Witness2: SumWitness, DropS: DropGlue>(_ param0: Value, _ witness2: Witness2.Type, _ dropS: DropS.Type, _ caller: Location) throws(Panic) -> Sum where Witness2.Value == Sum, Witness2.Item == Item, DropS.Value == Sum {
        unmetProvided(.sum)
    }

    public static func product<Product, Witness2: ProductWitness, DropP: DropGlue>(_ param0: Value, _ witness2: Witness2.Type, _ dropP: DropP.Type, _ caller: Location) throws(Panic) -> Product where Witness2.Value == Product, Witness2.Item == Item, DropP.Value == Product {
        unmetProvided(.product)
    }

    public static func cmp<Iterable, Witness1: IntoIteratorWitness, Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ caller: Location) throws(Panic) -> Ordering where Witness1.Value == Iterable, Witness1.Item == Item, Witness2.Value == Item, Witness3.Value == Item, Witness3.Other == Item, Witness4.Value == Item, Witness4.Other == Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter {
        unmetProvided(.cmp)
    }

    public static func cmpBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Ordering>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Ordering where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item {
        unmetProvided(.cmpBy)
    }

    public static func partialCmp<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Ordering> where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.partialCmp)
    }

    public static func partialCmpBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Swift.Optional<Ordering>>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Swift.Optional<Ordering> where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item {
        unmetProvided(.partialCmpBy)
    }

    public static func eq<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.eq)
    }

    public static func eqBy<Iterable, Witness3: IntoIteratorWitness, DropI: DropGlue, DropIntoIter3: DropGlue, DropItem3: DropGlue>(_ param0: Value, _ param1: Iterable, _ param2: Owning<Item, Witness3.Item, Location, Location, Swift.Bool>, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter3: DropIntoIter3.Type, _ dropItem3: DropItem3.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness3.Value == Iterable, DropI.Value == Iterable, DropIntoIter3.Value == Witness3.IntoIter, DropItem3.Value == Witness3.Item {
        unmetProvided(.eqBy)
    }

    public static func ne<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.ne)
    }

    public static func lt<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.lt)
    }

    public static func le<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.le)
    }

    public static func gt<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.gt)
    }

    public static func ge<Iterable, Witness1: IntoIteratorWitness, Witness2: PartialOrdWitness, Witness3: PartialEqWitness, DropI: DropGlue, DropIntoIter1: DropGlue, DropItem1: DropGlue>(_ param0: Value, _ param1: Iterable, _ witness1: Witness1.Type, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ dropI: DropI.Type, _ dropIntoIter1: DropIntoIter1.Type, _ dropItem1: DropItem1.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness1.Value == Iterable, Witness2.Value == Item, Witness2.Other == Witness1.Item, Witness3.Value == Item, Witness3.Other == Witness1.Item, DropI.Value == Iterable, DropIntoIter1.Value == Witness1.IntoIter, DropItem1.Value == Witness1.Item {
        unmetProvided(.ge)
    }

    public static func isSorted<Witness2: PartialOrdWitness, Witness3: PartialEqWitness>(_ param0: Value, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness2.Value == Item, Witness2.Other == Item, Witness3.Value == Item, Witness3.Other == Item {
        unmetProvided(.isSorted)
    }

    public static func isSortedBy(_ param0: Value, _ param1: Owning<Item, Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Bool {
        unmetProvided(.isSortedBy)
    }

    public static func isSortedByKey<Key, Witness4: PartialOrdWitness, Witness5: PartialEqWitness, DropK: DropGlue>(_ param0: Value, _ param1: Owning<Item, Location, Location, Key>, _ witness4: Witness4.Type, _ witness5: Witness5.Type, _ dropK: DropK.Type, _ caller: Location) throws(Panic) -> Swift.Bool where Witness4.Value == Key, Witness4.Other == Key, Witness5.Value == Key, Witness5.Other == Key, DropK.Value == Key {
        unmetProvided(.isSortedByKey)
    }
}

public protocol DoubleEndedProvidedWitness {
    associatedtype Value
    associatedtype Bound0: IteratorWitness where Bound0.Value == Value

    /// Whether the impl writes its own of `method`.
    static func owns(_ method: OwnedProvided) -> Swift.Bool

    static func advanceBackBy(_ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> RustResult<(), Swift.UInt>

    static func rfind(_ param0: MutRef<Value>, _ param1: Owning<Bound0.Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Optional<Bound0.Item>
}

extension DoubleEndedProvidedWitness {
    public static func owns(_ method: OwnedProvided) -> Swift.Bool { false }

    public static func advanceBackBy(_ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location) throws(Panic) -> RustResult<(), Swift.UInt> {
        unmetProvided(.advanceBackBy)
    }

    public static func rfind(_ param0: MutRef<Value>, _ param1: Owning<Bound0.Item, Location, Location, Swift.Bool>, _ caller: Location) throws(Panic) -> Swift.Optional<Bound0.Item> {
        unmetProvided(.rfind)
    }
}

public protocol ExactSizeProvidedWitness {
    associatedtype Value

    /// Whether the impl writes its own of `method`.
    static func owns(_ method: OwnedProvided) -> Swift.Bool

    static func isEmpty(_ param0: Value, _ caller: Location) throws(Panic) -> Swift.Bool
}

extension ExactSizeProvidedWitness {
    public static func owns(_ method: OwnedProvided) -> Swift.Bool { false }

    public static func isEmpty(_ param0: Value, _ caller: Location) throws(Panic) -> Swift.Bool {
        unmetProvided(.isEmpty)
    }
}

