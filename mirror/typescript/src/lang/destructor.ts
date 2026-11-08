/**
 * Where a value of a type whose `Drop` impl has bounds keeps the records of them, from where it
 * is built, for its destructor: whatever drops the value need not know its type's arguments.
 */
export const RECORDS: unique symbol = Symbol("rydshift.destructor.records");

/** The layouts of generic fields that generated drop glue needs. */
export const LAYOUTS: unique symbol = Symbol("rydshift.destructor.layouts");
