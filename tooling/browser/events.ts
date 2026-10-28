// Typed events, from webref's list of them: for each event type, a trait `On<Type>` whose
// method listens to it, implemented for each interface the event is dispatched at, with the
// interface it is dispatched as. Where browser-compat-data says an engine still dispatches it
// as the interface's parent (`click` was a `MouseEvent` before it was a `PointerEvent`), the
// listener takes the parent: what every engine dispatches. Listening needs no feature's token:
// an engine without the event never fires it.
import type { WebrefEvent } from "./inputs.ts";
import { ancestors, type Model } from "./model.ts";
import { memberName, typeName } from "../bindings/names.ts";
import type { SupportTable } from "./support.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** An event type's trait, and the interfaces it is implemented for. */
export type EventTrait = {
	readonly type: string;
	readonly name: string;
	readonly method: string;
	/** Each interface the event is dispatched at, and the interface of the events it is handed there. */
	readonly targets: ReadonlyMap<string, string>;
};

/** The typed events of the interfaces that are generated. */
export function planEvents(events: readonly WebrefEvent[], model: Model, support: SupportTable, generated: ReadonlySet<string>): EventTrait[] {
	const byType = new Map<string, Map<string, string>>();
	for (const event of events) {
		if (event.interface === undefined) continue;
		for (const { target } of event.targets ?? []) {
			const holders = [target, ...ancestors(model, target).map((ancestor) => ancestor.name)];
			// An interface the IDL does not make an `EventTarget` dispatches nothing a listener hears.
			if (!generated.has(target) || !holders.includes("EventTarget")) continue;
			const shipped = support.first(holders.map((holder) => `api.${holder}.${event.type}_event`));
			if (shipped === null || shipped.engines.length === 0) continue;
			const dispatched = widened(event.interface, shipped.key, model, support, generated);
			if (dispatched === null) continue;
			const targets = byType.get(event.type) ?? new Map<string, string>();
			const known = targets.get(target);
			targets.set(target, known === undefined ? dispatched : common(known, dispatched, model));
			byType.set(event.type, targets);
		}
	}
	return [...byType.entries()]
		.sort(([first], [second]) => codeUnitOrder(first, second))
		.map(([type, targets]) => ({ type, name: `On${typeName(type)}`, method: `on_${memberName(type).replace(/_$/, "")}`, targets }));
}

/**
 * The interface every engine dispatches the event as: `name`, or its parent where an engine
 * still dispatches the parent, as `<event key>.type_<interface>` not being widely available says.
 */
function widened(name: string, key: string, model: Model, support: SupportTable, generated: ReadonlySet<string>): string | null {
	let current: string | null = name;
	while (current !== null) {
		const subfeature = support.of(`${key}.type_${current.toLowerCase()}`);
		if (subfeature === null || subfeature.widely) return generated.has(current) ? current : null;
		current = model.interfaces.get(current)?.inherits ?? null;
	}
	return null;
}

/** The nearest interface both `first` and `second` are. */
function common(first: string, second: string, model: Model): string {
	const chain = [first, ...ancestors(model, first).map((ancestor) => ancestor.name)];
	const other = new Set([second, ...ancestors(model, second).map((ancestor) => ancestor.name)]);
	return chain.find((name) => other.has(name)) ?? "Event";
}

/** The Rust of an event's trait and its impls. */
export function renderEventTrait(event: EventTrait): string {
	let text = `/// Listening to \`${event.type}\` events.\npub trait ${event.name} {\n`;
	text += `    /// The interface of the \`${event.type}\` events a listener is handed.\n    type Event: Interface;\n\n`;
	text += `    /// Calls \`callback\` with each \`${event.type}\` event, until the listener is dropped.\n`;
	text += `    fn ${event.method}(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;\n}\n\n`;
	for (const [target, dispatched] of [...event.targets.entries()].sort(([first], [second]) => codeUnitOrder(first, second))) {
		text += `impl ${event.name} for ${typeName(target)} {\n    type Event = ${typeName(dispatched)};\n\n`;
		text += `    fn ${event.method}(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {\n`;
		text += `        EventListener::typed(self, "${event.type}", callback)\n    }\n}\n\n`;
	}
	return text;
}
