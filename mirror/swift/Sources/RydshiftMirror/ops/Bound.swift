/// `core::ops::Bound`: an end of a range.
public enum Bound<T> {
    case Included(T)
    case Excluded(T)
    case Unbounded
}
