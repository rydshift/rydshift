// The `Layouts` namespace: the layout of a type generic code builds, composed of the layouts of
// the parts it is handed as rustc lays out the same parts.
export { array, enumeration, identified, identityOf, laid, setTabled, structure, tabled, tuple, unread } from "../sort/compose.ts";
export {
	enclosingLayout,
	fieldOffset,
	queriedArray,
	queriedLayout,
	unsizedLayout,
	unsizedSize,
} from "../sort/rust-layout.ts";
export { DebugLayout } from "../sort/layout-debug.ts";
