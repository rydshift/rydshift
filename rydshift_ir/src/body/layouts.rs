//! How the elements of a collection lie, as rustc lays them out or as the layouts an item is
//! handed measure them.

/// How a collection's elements lie, as rustc lays out what holds them: in `Bytes`, a number where
/// their types are known.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElementLayout<Bytes = u64> {
    /// In a row, `size` bytes each at `align`: a slice's, a vector's or a deque's. Elements of no
    /// size lie at their alignment.
    Row { size: Bytes, align: Bytes },
    /// In a hash table's entries of `size` bytes at `align`, the key `key` bytes into one and the
    /// value `value`. Entries of no size lie at their alignment, as hashbrown's buckets do.
    Entries {
        size: Bytes,
        align: Bytes,
        key: Bytes,
        value: Bytes,
    },
    /// In a B-tree's nodes of `node` bytes: keys of `key` bytes in a row from `keys`, and values
    /// of `value` bytes from `values`.
    Nodes {
        node: Bytes,
        key: Bytes,
        value: Bytes,
        keys: Bytes,
        values: Bytes,
    },
    /// In what holds one of them, of `size` bytes: an option's payload `first` bytes in, a
    /// result's `Ok` payload `first` and its `Err` payload `second`, and a cell's or a lock's value
    /// `first`, as a linked list's element does in its node.
    /// Where there is one, `second` is `first`.
    Payloads {
        size: Bytes,
        first: Bytes,
        second: Bytes,
    },
}

impl<Bytes> ElementLayout<Bytes> {
    /// The layout with each of its measures as `measure` gives it.
    pub fn measured<Measured>(
        self,
        mut measure: impl FnMut(Bytes) -> Option<Measured>,
    ) -> Option<ElementLayout<Measured>> {
        Some(match self {
            Self::Row { size, align } => ElementLayout::Row {
                size: measure(size)?,
                align: measure(align)?,
            },
            Self::Entries {
                size,
                align,
                key,
                value,
            } => ElementLayout::Entries {
                size: measure(size)?,
                align: measure(align)?,
                key: measure(key)?,
                value: measure(value)?,
            },
            Self::Nodes {
                node,
                key,
                value,
                keys,
                values,
            } => ElementLayout::Nodes {
                node: measure(node)?,
                key: measure(key)?,
                value: measure(value)?,
                keys: measure(keys)?,
                values: measure(values)?,
            },
            Self::Payloads {
                size,
                first,
                second,
            } => ElementLayout::Payloads {
                size: measure(size)?,
                first: measure(first)?,
                second: measure(second)?,
            },
        })
    }
}

/// How the elements lie of a collection of a generic type: as the layouts the item is handed at
/// `site` measure them.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HandedLayout {
    pub site: crate::layout::LayoutSite,
    pub elements: ElementLayout<HandedBytes>,
}

/// How elements lie: measured where their type is known, or by what the item is handed.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum LaidElements {
    Known(ElementLayout),
    Handed(HandedLayout),
}

/// How the elements lie of the slice the call at `span` hands at `position` as a reference to a
/// type parameter, which generic code reads the address of as that of any value.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct OperandRow {
    pub span: crate::symbol::SpanId,
    pub position: usize,
    /// The slice a `Cow` nested inside the operand borrows, where the row is that `Cow`'s, of a
    /// value of a type parameter generic code takes inside another type: none for the operand's
    /// own slice or `Cow`.
    pub nested: Option<crate::types::Type>,
    pub elements: LaidElements,
}

impl OperandRow {
    /// The position of the rows of what the call gives rather than of an operand: each `Cow`
    /// nested in it, which generic code lends the methods of an object it gives.
    pub const OUTPUT: usize = usize::MAX;
}

/// A measure of the layout at `layout` among those a site hands.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandedBytes {
    Size {
        layout: usize,
    },
    Align {
        layout: usize,
    },
    /// How far into it `field` of `variant` lies.
    Field {
        layout: usize,
        variant: usize,
        field: usize,
    },
}
