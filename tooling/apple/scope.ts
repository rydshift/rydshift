// What of Foundation is bound. A translated program computes with Rust's own types, which the
// runtime implements as Rust's standard library does: dates, collections and text are Rust's, and
// so are files and the environment. What is bound of Foundation is what Rust has nothing of, its
// services, and the types the other frameworks and those services take and give.
import type { Binding } from "./bindings.ts";
import type { BoundType, RustModule, Skip } from "./plan.ts";

/** The Rust module of Foundation, which is bound only as far as it is reached. */
const FOUNDATION: RustModule = "foundation";

/** Foundation's services, by their Swift paths: what a platform does that Rust's standard library
 * has nothing of. */
const SERVICES: ReadonlySet<string> = new Set([
	// Networking over HTTPS, which no translated crate reaches.
	"Foundation.URLSession",
	"Foundation.URLSessionConfiguration",
	"Foundation.URLSessionTask",
	"Foundation.URLSessionDataTask",
	"Foundation.URLSessionDownloadTask",
	"Foundation.URLSessionUploadTask",
	"Foundation.URLSessionWebSocketTask",
	"Foundation.URLRequest",
	"Foundation.URLResponse",
	"Foundation.HTTPURLResponse",
	// The run loop, its timers, and what it tells the program.
	"Foundation.RunLoop",
	"Foundation.Timer",
	"Foundation.NotificationCenter",
	"Foundation.Notification",
	"Foundation.NSNotification.Name",
	// What the system keeps for the app and the user.
	"Foundation.UserDefaults",
	"Foundation.NSUbiquitousKeyValueStore",
	"Foundation.Bundle",
	"Foundation.ProcessInfo",
	"Foundation.UndoManager",
	"Foundation.NSUserActivity",
	"Foundation.NSFileCoordinator",
	// What is written for the user as the user's settings say.
	"Foundation.Locale",
	"Foundation.Formatter",
	"Foundation.DateFormatter",
	"Foundation.NumberFormatter",
	"Foundation.ByteCountFormatter",
	"Foundation.DateComponentsFormatter",
	"Foundation.DateIntervalFormatter",
	"Foundation.ListFormatter",
	"Foundation.MeasurementFormatter",
	"Foundation.PersonNameComponentsFormatter",
	"Foundation.RelativeDateTimeFormatter",
]);

/** Of `types`, those bound: every type of the other frameworks, Foundation's services, and what
 * `bindings`, made over every type, of the others and of the services name, with what each of
 * those needs to be declared; and why each type of Foundation's that is not is left out. */
export function scopedTypes(types: ReadonlyMap<string, BoundType>, bindings: readonly Binding[]): { types: Map<string, BoundType>; skipped: Skip[] } {
	const reached = new Set<string>();
	const pending: string[] = [];
	const reach = (precise: string | null) => {
		if (precise === null || reached.has(precise) || !types.has(precise)) return;
		reached.add(precise);
		pending.push(precise);
	};
	for (const type of types.values()) if (type.module !== FOUNDATION || SERVICES.has(type.swift)) reach(type.precise);
	// What the roots' bindings name is reached; a reached type of Foundation's names nothing more.
	const roots = new Set(reached);
	for (const binding of bindings) {
		const rooted = binding.owner === null ? binding.module !== FOUNDATION : roots.has(binding.owner);
		if (rooted) for (const named of binding.references) reach(named);
	}
	// What a reached type needs to be declared: its superclass, the protocols it conforms to and
	// what holds its parameters, the types of its fields, and what its requirements give.
	for (let next = pending.pop(); next !== undefined; next = pending.pop()) {
		const kind = types.get(next)?.kind;
		if (kind === undefined) continue;
		switch (kind.kind) {
			case "class":
				reach(kind.superclass);
				break;
			case "structure":
				for (const parameter of kind.parameters) reach(parameter.bound);
				for (const conformance of kind.conformances) {
					reach(conformance.protocol);
					for (const bounds of conformance.bounds.values()) for (const bound of bounds) reach(bound);
				}
				break;
			case "record":
				for (const field of kind.fields) reach(field.holds);
				break;
			case "direct":
				for (const requirement of kind.requirements) if (requirement.access === "property") reach(requirement.gives);
				break;
			case "protocol":
			case "raw":
			case "cases":
			case "text":
				break;
		}
	}
	const kept = new Map<string, BoundType>();
	const skipped: Skip[] = [];
	for (const [precise, type] of types) {
		if (reached.has(precise)) kept.set(precise, type);
		else skipped.push({ what: type.swift, reason: "Foundation's data, which a translation computes with Rust's own types" });
	}
	return { types: kept, skipped };
}
