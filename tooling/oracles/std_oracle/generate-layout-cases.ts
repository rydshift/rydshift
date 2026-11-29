// Writes the layout oracle's cases (`src/bin/layout_oracle/cases.rs`): types nested of tuples,
// arrays, structs and enums of every `repr` over primitives with and without niches, each with
// the recipe the Swift runtime composes its layout by. A seeded generator, so the cases are the
// same on every run: `pixi run generate:layout-cases`.

const CASES = 4000;
const OUT = new URL("src/bin/layout_oracle/cases.rs", import.meta.url);

/// A primitive, by the recipe's name for it and Rust's.
const LEAVES: [string, string][] = [
  ["u8", "u8"], ["i8", "i8"], ["u16", "u16"], ["i16", "i16"], ["u32", "u32"], ["i32", "i32"],
  ["u64", "u64"], ["i64", "i64"], ["u128", "u128"], ["i128", "i128"], ["usize", "usize"],
  ["isize", "isize"], ["f32", "f32"], ["f64", "f64"], ["bool", "bool"], ["char", "char"],
  ["unit", "()"], ["ref", "&'static u8"], ["box", "Box<u8>"], ["nz8", "std::num::NonZeroU8"],
  ["nz32", "std::num::NonZeroU32"], ["nz64", "std::num::NonZeroU64"],
  ["never", "std::convert::Infallible"],
];

/// The integers a `repr` may name for an enum's discriminant, with their range.
const REPR_INTS: [string, bigint, bigint][] = [
  ["u8", 0n, 255n], ["i8", -128n, 127n], ["u16", 0n, 65535n], ["i16", -32768n, 32767n],
  ["u32", 0n, 4294967295n], ["i32", -2147483648n, 2147483647n], ["u64", 0n, 1000000n],
  ["i64", -1000000n, 1000000n],
];

// `LAYOUT_SEED` draws other cases, to look further than the committed ones do.
let state = Number(Deno.env.get("LAYOUT_SEED") ?? 0x9e3779b9) >>> 0 || 0x9e3779b9;
function random(): number {
  state ^= state << 13;
  state ^= state >>> 17;
  state ^= state << 5;
  state >>>= 0;
  return state / 0x1_0000_0000;
}
function below(count: number): number {
  return Math.floor(random() * count);
}
function pick<T>(items: T[]): T {
  return items[below(items.length)];
}

/// A type: its recipe, its Rust spelling, and bounds on its size, which keep an enum's variants
/// close enough in size that clippy takes none for too large.
interface Made {
  recipe: string;
  rust: string;
  least: number;
  most: number;
  /// Whether it holds a `repr(align)` type, which no packed struct may.
  aligned?: boolean;
}

const LEAF_SIZES: Record<string, number> = {
  u8: 1, i8: 1, u16: 2, i16: 2, u32: 4, i32: 4, u64: 8, i64: 8, u128: 16, i128: 16, usize: 8,
  isize: 8, f32: 4, f64: 8, bool: 1, char: 4, unit: 0, ref: 8, box: 8, nz8: 1, nz32: 4, nz64: 8,
  never: 0,
};

/// Bounds on the size of what holds `parts` side by side.
function together(parts: Made[]): [number, number] {
  return [
    parts.reduce((sum, part) => sum + part.least, 0),
    parts.reduce((sum, part) => sum + part.most + 16, 16),
  ];
}

const declarations: string[] = [];

function leaf(): Made {
  // `never` is rare: one uninhabited part makes a whole tuple uninhabited.
  const [recipe, rust] = random() < 0.03 ? LEAVES[LEAVES.length - 1] : pick(LEAVES.slice(0, -1));
  return { recipe, rust, least: LEAF_SIZES[recipe], most: LEAF_SIZES[recipe] };
}

function made(depth: number): Made {
  if (depth === 0 || random() < 0.35) return leaf();
  const shape = below(4);
  if (shape === 0) {
    const parts = Array.from({ length: 2 + below(3) }, () => made(depth - 1));
    const [least, most] = together(parts);
    const aligned = parts.some((part) => part.aligned);
    // Each tuple and array is named, so no one type is complex enough for clippy.
    const name = `T${declarations.length}`;
    declarations.push(`pub(crate) type ${name} = (${parts.map((part) => part.rust).join(", ")});`);
    return {
      recipe: `(${parts.map((part) => part.recipe).join(",")})`,
      rust: name,
      least,
      most,
      aligned,
    };
  }
  if (shape === 1) {
    const element = made(depth - 1);
    const count = below(5);
    const name = `A${declarations.length}`;
    declarations.push(`pub(crate) type ${name} = [${element.rust}; ${count}];`);
    return {
      recipe: `[${element.recipe};${count}]`,
      rust: name,
      least: element.least * count,
      most: element.most * count,
      aligned: element.aligned,
    };
  }
  if (shape === 2) return structure(depth);
  return enumeration(depth);
}

function structure(depth: number): Made {
  const fields = Array.from({ length: below(5) }, () => made(depth - 1));
  const name = `S${declarations.length}`;
  const flags: string[] = [];
  const reprs: string[] = [];
  if (random() < 0.25) {
    flags.push("c");
    reprs.push("C");
  }
  const roll = random();
  if (roll < 0.1) {
    const pack = pick([1, 2, 4]);
    flags.push(`p${pack}`);
    reprs.push(`packed(${pack})`);
  } else if (roll < 0.2) {
    const align = pick([2, 8, 16]);
    flags.push(`a${align}`);
    reprs.push(`align(${align})`);
  }
  const packed = flags.some((flag) => flag.startsWith("p"));
  let attribute = reprs.length ? `#[repr(${reprs.join(", ")})]\n` : "";
  if (packed && !flags.includes("c")) {
    attribute =
      `#[expect(clippy::repr_packed_without_abi, reason = "the oracle lays out a packed \`repr(Rust)\` struct")]\n${attribute}`;
  }
  // A packed struct may hold no field that needs dropping, as `Box` does, nor one aligned by
  // a `repr`.
  const held = packed
    ? fields.map((field) =>
      field.rust.includes("Box") || field.aligned
        ? { recipe: "u64", rust: "u64", least: 8, most: 8 }
        : field)
    : fields;
  declarations.push(`${attribute}pub(crate) struct ${name}(${held.map((field) => field.rust).join(", ")});`);
  const [least, most] = together(held);
  return {
    recipe: `S{${flags.join("+")}|${held.map((field) => field.recipe).join(",")}}`,
    rust: name,
    least,
    most,
    aligned: flags.some((flag) => flag.startsWith("a")) || held.some((field) => field.aligned),
  };
}

function enumeration(depth: number): Made {
  const count = 1 + below(4);
  // Variants close enough in size that clippy takes none for too large.
  let variants: Made[][];
  do {
    variants = Array.from({ length: count }, () =>
      Array.from({ length: below(4) }, () => made(depth - 1)));
  } while (
    Math.max(...variants.map((fields) => together(fields)[1])) -
        Math.min(...variants.map((fields) => together(fields)[0])) > 190
  );
  const name = `E${declarations.length}`;
  const flags: string[] = [];
  const reprs: string[] = [];
  if (random() < 0.2) {
    flags.push("c");
    reprs.push("C");
  }
  let integer: [string, bigint, bigint] | undefined;
  // `repr(C)` with an integer conflicts where no variant holds a field.
  if (!flags.includes("c") && random() < 0.25) {
    integer = pick(REPR_INTS);
    flags.push(`i:${integer[0]}`);
    reprs.push(integer[0]);
  }
  if (random() < 0.05) {
    const align = pick([2, 8]);
    flags.push(`a${align}`);
    reprs.push(`align(${align})`);
  }
  // Explicit discriminants, which a field's variant takes only under a primitive `repr`.
  let discriminants: bigint[] | undefined;
  if (integer && random() < 0.4) {
    const [, low, high] = integer;
    const chosen = new Set<bigint>();
    while (chosen.size < count) {
      const span = Number(high - low < 1000n ? high - low : 1000n);
      const value = random() < 0.5 ? low + BigInt(below(span + 1)) : high - BigInt(below(span + 1));
      chosen.add(value);
    }
    discriminants = [...chosen];
  }
  const attribute = reprs.length ? `#[repr(${reprs.join(", ")})]\n` : "";
  const body = variants.map((fields, index) => {
    const tuple = fields.length ? `(${fields.map((field) => field.rust).join(", ")})` : "";
    const value = discriminants ? ` = ${discriminants[index]}` : "";
    return `    V${index}${tuple}${value},`;
  }).join("\n");
  declarations.push(`${attribute}pub(crate) enum ${name} {\n${body}\n}`);
  const sizes = variants.map(together);
  const recipe = variants.map((fields, index) => {
    const value = discriminants ? `=${discriminants[index]}:` : "";
    return value + fields.map((field) => field.recipe).join(",");
  }).join(";");
  return {
    recipe: `E{${flags.join("+")}|${recipe}}`,
    rust: name,
    least: Math.min(...sizes.map(([least]) => least)),
    most: Math.max(...sizes.map(([, most]) => most)) + 16,
    aligned: flags.some((flag) => flag.startsWith("a")) ||
      variants.some((fields) => fields.some((field) => field.aligned)),
  };
}

const cases: Made[] = [];
for (let index = 0; index < CASES; index += 1) cases.push(made(3));

// Each case's type is named, as clippy wants a complex one.
const aliases = cases
  .map((made, index) => `type Case${index} = ${made.rust};`)
  .join("\n");
const calls = cases
  .map((made, index) => `    case::<Case${index}>(out, "${made.recipe}")?;`)
  .join("\n");
const source = `// Generated by \`tooling/oracles/std_oracle/generate-layout-cases.ts\`: the layout oracle's cases, each a type
// and the recipe the Swift runtime composes its layout by.

use std::io::{self, Write};
use std::mem::{align_of, size_of};

${declarations.join("\n\n")}

${aliases}

/// One case: its recipe, then rustc's size and alignment of the type, and the sizes of an option
/// and of an option of an option of it, which follow from its niche.
fn case<T>(out: &mut impl Write, recipe: &str) -> io::Result<()> {
    writeln!(
        out,
        "{recipe}\\t{}\\t{}\\t{}\\t{}",
        size_of::<T>(),
        align_of::<T>(),
        size_of::<Option<T>>(),
        size_of::<Option<Option<T>>>()
    )
}

pub(crate) fn write_cases(out: &mut impl Write) -> io::Result<()> {
${calls}
    Ok(())
}
`;
await Deno.writeTextFile(OUT, source);
const formatted = await new Deno.Command("rustfmt", { args: ["--edition", "2024", OUT.pathname] }).output();
if (!formatted.success) throw new Error(`rustfmt could not format the cases:\n${new TextDecoder().decode(formatted.stderr)}`);
console.log(`wrote ${cases.length} layout cases and ${declarations.length} declarations`);
