# Const parameters and layouts

## Const parameters

A const parameter is none of Swift's: a type keeps none, and a function of a module or of a type's
own impl is handed the value of each of its impl's and its own after its witnesses
(`items/consts.rs`), then the layout of each a sort in it reads (`layouts/`, `layout<index>`), which
a call passes from its const arguments and its site; a trait's method is handed the value of each of
its own after what its own type parameters build, by requirement, member and default alike, which
each call through the trait hands. A constant generic code computes of its const parameters, under
`generic_const_exprs`, is a caseless enum of `ConstValue` generic at the kinds of those in scope,
whose `value` is the operation over theirs or, where rustc keeps the constant's body (a call of a
`const fn`, an integer's method, a type's size), that body lowered as the item it is written in
lowers it, the enum generic at the layouts that item is handed too (`items/consts/computed.rs`); the
driver resolves each such body with the module that names it (`Module::computed`).

## Layouts

A layout is a type too, of the runtime's `TypeLayoutKind`: one the module knows is a caseless enum
of it (`_Layout<index>`), and one of a type built of parameters (a tuple, an array, a struct or an
enum of them) a caseless enum generic at the layouts of its atoms, the parameters and projections it
holds, which composes theirs as rustc lays the type out (`_Composed<index>`, `layouts/kinds.rs`); so
what an item is handed is only its atoms' layouts, finite whatever types reach it. A non-ADT handed
to `mem::discriminant` therefore always carries its type layout. The instantiated composed layout
kind whose identity generic code reads looks it up in the program's table (`TypeId.composed`, which
`StdLocations` holds), by rustc's hash of the type as its item writes it and its atoms' identities.
Each member of such an enum reads the table only where it is read, so an instance the build did not
tabulate, a requirement of an impl the call does not select, fails only if read, which nothing does;
the same type at a call that names it in full is `UnreadLayout`, every member of which fails.
One only a hash map's growth reads, which may be missing, is a type of the runtime's
`TableItemsKind`, whose layout is optional (`TableItems.Of`, `TableItems.Missing`); one composed of
such atoms binds each and is missing where any is.

`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read these layouts directly: concrete
queries use rustc's known answer and generic queries read the handed layout type. A trait object
retains the concrete `RustLayout` from its unsizing coercion for dynamic `*_val` queries;
`offset_of!` remains the constant rustc resolves. `type_name` and `type_name_of_val` of a type a
call names in full are the constant rustc's intrinsic gives; of a type parameter, the handed layout
type's `name()`. Every `Need` in generated code is lowered inside
the function, witness or member scope whose classified requirements supply it; meeting one outside
such a scope is an internal error.

A trait impl's witness is generic at each one its record is handed, which a proof's site gives; a
direct call carries those before the selected function's layouts and its trait method's
requirements. The witness is also generic at the drop glue of each type parameter whose values it
may drop (`DropGlue`, `drops/glues.rs`), as a protocol's requirement takes no more than its own, and
at that of what each of its bounds gives itself, which whoever names the witness hands, once for
each bound however many of its other bounds reach the same type (`drops/projected/witnesses.rs`),
and at a type of each const parameter of its impl (`ConstValue`, a caseless enum of the module per
scalar or structural constant a proof names, `items/consts.rs`). Functions and a type's `_drop` take
those kinds as metatypes, so a const parameter can be read, handed on to another witness, or handed
to its destructor. What a trait method's own type parameters build that an impl's method or its
default sorts by, each call of the method hands after the witnesses of its bounds, by requirement,
member and default alike (`Required<index>`, `layouts/required.rs`), and a direct call of the member
hands it from its site after what the function itself needs.

A trait method's own type parameters whose values it may drop are handed their drops after its
witnesses, by requirement, impl and default alike (`generics/methods.rs`), generic code asks an
`Ord` it is handed for its `maxDropping`, `minDropping` and `clampDropping`, handed the glue of what
they drop, as an iterator's `max` and `min` of items with glue do, a bound by `IntoIterator` drops
what it makes through `_dropIntoIter` (`GluedIterable` for an iterator of the crate's), and an impl
that takes a runtime object where its trait takes a `&mut` of a type parameter meets the requirement
with an overload that reads the `MutRef`; where that method also returns the mutable object, the
overload returns a `MutRef` that reads it and transfers a replacement into it. A slice mismatch is
adapted between that generic `MutRef<ArraySlice>` and the runtime's mutable window, in both
directions (`impls/adapted/`, `recast/lent.rs`, `slice/MutSlice.swift`).
