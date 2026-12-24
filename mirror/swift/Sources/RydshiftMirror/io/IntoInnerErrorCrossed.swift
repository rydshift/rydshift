// What generic code that holds what a writer wraps otherwise gives back of a flush that failed: the
// same failure, around the writer crossed to the caller's side.

extension IntoInnerError {
    /// The same failure, of `writer`, this one's writer as the other side holds it.
    public func crossedWriter<Other>(_ writer: Other) -> IntoInnerError<Other> {
        IntoInnerError<Other>(writer, failure)
    }
}
