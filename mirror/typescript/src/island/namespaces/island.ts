// The `Island` namespace: exactly the functions generated code reaches through it.
export { begin, call, claim, load, send, sendChanging } from "../island.ts";
export { handle, release } from "../handle.ts";
export { fmtError, formatted, formatter } from "../format.ts";
export {
  bool,
  char,
  f32,
  f64,
  i128,
  i128Number,
  i16,
  i32,
  i64,
  i64Number,
  i8,
  isize,
  u128,
  u128Number,
  u16,
  u32,
  u64,
  u64Number,
  u8,
  usize,
} from "../codec.ts";
export {
  array,
  finish,
  hashMap,
  names,
  of,
  option,
  ownedVec,
  readVariant,
  result,
  rustString,
  string,
  text,
  unit,
  variant,
  vec,
  writeVariant,
} from "../wire.ts";
