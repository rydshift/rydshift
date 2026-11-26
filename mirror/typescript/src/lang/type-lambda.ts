/**
 * A generic associated type as TypeScript names it: a type of its own arguments, which `Applied`
 * gives at them. The value an impl gives one is an interface whose `target` reads them from
 * `this["arguments"]`, so a type parameter that stands for the associated type stands for every
 * value it takes.
 */
export interface TypeLambda {
	readonly arguments: readonly unknown[];
	readonly target: unknown;
}

/** What `Lambda` gives at `Arguments`. */
export type Applied<Lambda extends TypeLambda, Arguments extends readonly unknown[]> =
	(Lambda & { readonly arguments: Arguments })["target"];
