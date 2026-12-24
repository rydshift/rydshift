import { viewedOrigin } from "../lang/address.ts";
import type { Numbered } from "./cells.ts";

/**
 * Each cell's number with each crate it has crossed to, which it keeps from one loan to the next. A
 * view of a cell, as generic code is handed, is the cell it views, so either crosses as that cell.
 */
class LinkedCells {
	private readonly linked = new WeakMap<object, Numbered>();

	get(cell: object): Numbered | undefined {
		return this.linked.get(viewedOrigin(cell));
	}

	set(cell: object, linked: Numbered): this {
		this.linked.set(viewedOrigin(cell), linked);
		return this;
	}
}

export const LINKED = new LinkedCells();
