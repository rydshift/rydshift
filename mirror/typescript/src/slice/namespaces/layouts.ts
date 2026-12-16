// The `Layouts` namespace: the layout of a type generic code builds, composed of the layouts of
// the parts it is handed as rustc lays out the same parts.
export { array, enumeration, identified, identityOf, laid, setTabled, structure, tabled, tuple, unframed, unread } from "../sort/compose.ts";
export {
	enclosingLayout,
	fieldOffset,
	fromSizeAlign,
	queriedArray,
	queriedLayout,
	unsizedLayout,
	unsizedSize,
} from "../sort/rust-layout.ts";
export { framed, framing } from "../sort/frames.ts";
export { measuring } from "../sort/measure.ts";
export {
	CloneLayout,
	CloneLayoutError,
	DebugLayout,
	DebugLayoutError,
	DisplayLayoutError,
	HashLayout,
	PartialEqLayout,
	PartialEqLayoutError,
} from "../sort/layout-debug.ts";
