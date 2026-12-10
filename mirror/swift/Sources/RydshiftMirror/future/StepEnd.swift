// How a step of an async body ends: ready with what it gives, suspended, or, inside the body,
// at the end of a part of it the code around goes on from.

public enum StepEnd<Element> {
    /// The body ended, giving `T`.
    case ready(Element)
    /// The body suspended, its next step stored.
    case pending
    /// A part of the body run on its own, a `do`'s, ended normally: what follows it runs.
    case fell
    /// An iteration of a loop ended: the loop runs again.
    case again
}
