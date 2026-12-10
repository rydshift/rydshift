/// What an async body of the main actor's runs each step on: the main actor, which every poll of
/// such a future is already on, as Rust polls a future bound to the main thread nowhere else.
/// The machine's own `step` is its base class's, which runs on any thread, so it hands itself and
/// the poll's resumption here, and its steps run with them on the main actor, what they give and
/// throw carried back unchanged.
public enum OnMainActor {
    public static func run<Machine: AnyObject, Element>(
        _ machine: Machine, _ resumption: Resumption,
        _ body: @MainActor (Machine, Resumption) throws(Panic) -> Element
    ) throws(Panic) -> Element {
        // Both stay on the main actor, where the poll already is: `assumeIsolated` stops the
        // program otherwise.
        nonisolated(unsafe) let machine = machine
        nonisolated(unsafe) let resumption = resumption
        nonisolated(unsafe) var outcome: Result<Element, Panic>? = nil
        MainActor.assumeIsolated {
            do throws(Panic) {
                outcome = .success(try body(machine, resumption))
            } catch {
                outcome = .failure(error)
            }
        }
        switch outcome {
        case .success(let value)?: return value
        case .failure(let panic)?: throw panic
        case nil: fatalError("the main actor ran no step of an async body")
        }
    }
}
