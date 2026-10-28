// The names of the features' tokens: what a member not every engine ships takes, and detection
// gives.
import { typeName } from "../bindings/names.ts";

/** A Rust name made of a type's name and a member's, for a feature's token: `NavigatorShare`. */
export function featureName(interfaceName: string, member: string | null): string {
	return member === null ? typeName(interfaceName) : `${typeName(interfaceName)}${typeName(member)}`;
}
