import {
  f32Bits,
  f32FromBits,
  fadd,
  fmul,
  fromWords,
  highWord,
  lowWord,
  scalbn,
} from "./bits.ts";
import { EXP2_WORDS } from "./exp2-table.ts";

function tableValue(wordOffset: number): number {
  return fromWords(
    EXP2_WORDS[wordOffset] ?? 0,
    EXP2_WORDS[wordOffset + 1] ?? 0,
  );
}

export function exp2(input: number): number {
  let value = input;
  const high = highWord(value);
  const magnitude = high & 0x7fff_ffff;
  if (magnitude >= 0x408f_f000) {
    if (magnitude >= 0x4090_0000 && high >>> 31 === 0) return value * 2 ** 1023;
    if (magnitude >= 0x7ff0_0000) return -1 / value;
    if (high >>> 31 && value <= -1075) return 0;
  } else if (magnitude < 0x3c90_0000) return 1 + value;
  const redux = fromWords(0x4338_0000, 0) / 256;
  const reducedBitsValue = value + redux;
  let index = (lowWord(reducedBitsValue) + 128) >>> 0;
  const exponentWord = Math.floor(index / 256) * 256;
  const exponent = (exponentWord | 0) / 256;
  index %= 256;
  const rounded = reducedBitsValue - redux;
  let remainder = value - rounded;
  const offset = index * 4;
  const table = tableValue(offset);
  remainder -= tableValue(offset + 2);
  const polynomial = fromWords(0x3fe6_2e42, 0xfefa_39ef) +
    remainder *
      (fromWords(0x3fce_bfbd, 0xff82_c575) +
        remainder *
          (fromWords(0x3fac_6b08, 0xd704_a0a6) +
            remainder *
              (fromWords(0x3f83_b2ab, 0x88f7_0400) +
                remainder * fromWords(0x3f55_d880, 0x0387_5c74))));
  return scalbn(table + table * remainder * polynomial, exponent);
}

const F32_TABLE = new Uint32Array([
  0x3fe6_a09e,
  0x667f_3bcd,
  0x3fe7_a114,
  0x73eb_0187,
  0x3fe8_ace5,
  0x422a_a0db,
  0x3fe9_c491,
  0x82a3_f090,
  0x3fea_e89f,
  0x995a_d3ad,
  0x3fec_199b,
  0xdd85_529c,
  0x3fed_5818,
  0xdcfb_a487,
  0x3fee_a4af,
  0xa2a4_90da,
  0x3ff0_0000,
  0,
  0x3ff0_b558,
  0x6cf9_890f,
  0x3ff1_72b8,
  0x3c7d_517b,
  0x3ff2_387a,
  0x6e75_6238,
  0x3ff3_06fe,
  0x0a31_b715,
  0x3ff3_dea6,
  0x4c12_3422,
  0x3ff4_bfda,
  0xd536_2a27,
  0x3ff5_ab07,
  0xdd48_5429,
]);

export function exp2f(input: number): number {
  let value = Math.fround(input);
  const bits = f32Bits(value);
  const magnitude = bits & 0x7fff_ffff;
  if (magnitude > 0x42fc_0000) {
    if (magnitude > 0x7f80_0000) return value;
    if (bits >= 0x4300_0000 && bits < 0x8000_0000) return fmul(value, 2 ** 127);
    if (bits >= 0xc316_0000) return 0;
  } else if (magnitude <= 0x3300_0000) return fadd(1, value);
  const redux = f32FromBits(0x4b40_0000) / 16;
  const reducedBits = f32Bits(fadd(value, redux));
  let index = (reducedBits + 8) >>> 0;
  const exponent = (index | 0) >> 4;
  index &= 15;
  const rounded = f32FromBits(reducedBits) - redux;
  const remainder = value - rounded;
  const tableOffset = index * 2;
  const table = fromWords(
    F32_TABLE[tableOffset] ?? 0,
    F32_TABLE[tableOffset + 1] ?? 0,
  );
  const product = table * remainder;
  const result = table +
    product *
      (f32FromBits(0x3f31_7218) + remainder * f32FromBits(0x3e75_fdf0)) +
    product * (remainder * remainder) *
      (f32FromBits(0x3d63_59a4) + remainder * f32FromBits(0x3c1d_964e));
  return Math.fround(result * fromWords((0x3ff + exponent) << 20, 0));
}
