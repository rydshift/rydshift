//! Binary `serde::Deserializer` implementation.

use serde::de::{self, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde::{Deserializer, forward_to_deserialize_any};

use super::WireError;

pub(super) struct WireDeserializer<'de> {
    pub(super) bytes: &'de [u8],
    pub(super) depth: u32,
}

impl super::Nesting for WireDeserializer<'_> {
    fn depth(&mut self) -> &mut u32 {
        &mut self.depth
    }
}

impl<'de> WireDeserializer<'de> {
    fn read_byte(&mut self) -> Result<u8, WireError> {
        let (first, rest) = self
            .bytes
            .split_first()
            .ok_or_else(|| WireError::new("unexpected end of binary IR"))?;
        self.bytes = rest;
        Ok(*first)
    }

    fn read_slice(&mut self, len: usize) -> Result<&'de [u8], WireError> {
        let (head, rest) = self
            .bytes
            .split_at_checked(len)
            .ok_or_else(|| WireError::new("unexpected end of binary IR"))?;
        self.bytes = rest;
        Ok(head)
    }

    fn read_varint_u64(&mut self) -> Result<u64, WireError> {
        let mut value: u64 = 0;
        let mut shift: u32 = 0;
        loop {
            let byte = self.read_byte()?;
            let low = u64::from(byte & 0x7f);
            if shift >= 64 || (shift == 63 && low > 1) {
                return Err(WireError::new("varint overflow"));
            }
            value |= low << shift;
            if (byte & 0x80) == 0 {
                return Ok(value);
            }
            shift = shift.saturating_add(7);
        }
    }

    fn read_varint_u128(&mut self) -> Result<u128, WireError> {
        let mut value: u128 = 0;
        let mut shift: u32 = 0;
        loop {
            let byte = self.read_byte()?;
            let low = u128::from(byte & 0x7f);
            if shift >= 128 || (shift == 126 && low > 3) {
                return Err(WireError::new("u128 varint overflow"));
            }
            value |= low << shift;
            if (byte & 0x80) == 0 {
                return Ok(value);
            }
            shift = shift.saturating_add(7);
        }
    }

    fn read_usize(&mut self) -> Result<usize, WireError> {
        let wide = self.read_varint_u64()?;
        usize::try_from(wide)
            .map_err(|error| WireError::new(format!("length exceeds usize: {error}")))
    }
}

fn unzigzag_i64(value: u64) -> i64 {
    let bits = (value >> 1) ^ if (value & 1) != 0 { u64::MAX } else { 0 };
    i64::from_ne_bytes(bits.to_ne_bytes())
}

fn unzigzag_i128(value: u128) -> i128 {
    let bits = (value >> 1) ^ if (value & 1) != 0 { u128::MAX } else { 0 };
    i128::from_ne_bytes(bits.to_ne_bytes())
}

impl<'de> Deserializer<'de> for &mut WireDeserializer<'de> {
    type Error = WireError;

    fn is_human_readable(&self) -> bool {
        false
    }

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, WireError> {
        Err(WireError::new(
            "binary IR does not support self-describing deserialize_any",
        ))
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        match self.read_byte()? {
            0 => visitor.visit_bool(false),
            1 => visitor.visit_bool(true),
            _ => Err(WireError::new("invalid boolean byte")),
        }
    }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let byte = self.read_byte()?;
        visitor.visit_i8(i8::from_ne_bytes([byte]))
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let raw = unzigzag_i64(self.read_varint_u64()?);
        let value = i16::try_from(raw)
            .map_err(|error| WireError::new(format!("i16 out of range: {error}")))?;
        visitor.visit_i16(value)
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let raw = unzigzag_i64(self.read_varint_u64()?);
        let value = i32::try_from(raw)
            .map_err(|error| WireError::new(format!("i32 out of range: {error}")))?;
        visitor.visit_i32(value)
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_i64(unzigzag_i64(self.read_varint_u64()?))
    }

    fn deserialize_i128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_i128(unzigzag_i128(self.read_varint_u128()?))
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_u8(self.read_byte()?)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let raw = self.read_varint_u64()?;
        let value = u16::try_from(raw)
            .map_err(|error| WireError::new(format!("u16 out of range: {error}")))?;
        visitor.visit_u16(value)
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let raw = self.read_varint_u64()?;
        let value = u32::try_from(raw)
            .map_err(|error| WireError::new(format!("u32 out of range: {error}")))?;
        visitor.visit_u32(value)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_u64(self.read_varint_u64()?)
    }

    fn deserialize_u128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_u128(self.read_varint_u128()?)
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let bytes = self.read_slice(4)?;
        let array = <[u8; 4]>::try_from(bytes)
            .map_err(|error| WireError::new(format!("invalid f32 bytes: {error}")))?;
        visitor.visit_f32(f32::from_le_bytes(array))
    }

    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let bytes = self.read_slice(8)?;
        let array = <[u8; 8]>::try_from(bytes)
            .map_err(|error| WireError::new(format!("invalid f64 bytes: {error}")))?;
        visitor.visit_f64(f64::from_le_bytes(array))
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let raw = self.read_varint_u64()?;
        let scalar = u32::try_from(raw)
            .ok()
            .and_then(char::from_u32)
            .ok_or_else(|| WireError::new("invalid char scalar"))?;
        visitor.visit_char(scalar)
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let len = self.read_usize()?;
        let bytes = self.read_slice(len)?;
        let text = std::str::from_utf8(bytes)
            .map_err(|error| WireError::new(format!("invalid UTF-8: {error}")))?;
        visitor.visit_borrowed_str(text)
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let len = self.read_usize()?;
        let bytes = self.read_slice(len)?;
        visitor.visit_borrowed_bytes(bytes)
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        match self.read_byte()? {
            0 => visitor.visit_none(),
            1 => super::nested(self, |codec| visitor.visit_some(codec)),
            _ => Err(WireError::new("invalid Option tag")),
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, WireError> {
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, WireError> {
        super::nested(self, |codec| visitor.visit_newtype_struct(codec))
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let len = self.read_usize()?;
        visitor.visit_seq(FixedSeq {
            de: self,
            remaining: len,
        })
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, WireError> {
        visitor.visit_seq(FixedSeq {
            de: self,
            remaining: len,
        })
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, WireError> {
        visitor.visit_seq(FixedSeq {
            de: self,
            remaining: len,
        })
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        let len = self.read_usize()?;
        visitor.visit_map(FixedMap {
            de: self,
            remaining: len,
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, WireError> {
        visitor.visit_seq(FixedSeq {
            de: self,
            remaining: fields.len(),
        })
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, WireError> {
        visitor.visit_enum(WireEnum { de: self })
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        self.deserialize_u32(visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, WireError> {
        Err(WireError::new(
            "binary IR does not support deserialize_ignored_any",
        ))
    }
}

struct FixedSeq<'a, 'de> {
    de: &'a mut WireDeserializer<'de>,
    remaining: usize,
}

impl<'de> SeqAccess<'de> for FixedSeq<'_, 'de> {
    type Error = WireError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, WireError> {
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining = self.remaining.saturating_sub(1);
        super::nested(&mut *self.de, |codec| seed.deserialize(codec)).map(Some)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.remaining)
    }
}

struct FixedMap<'a, 'de> {
    de: &'a mut WireDeserializer<'de>,
    remaining: usize,
}

impl<'de> MapAccess<'de> for FixedMap<'_, 'de> {
    type Error = WireError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, WireError> {
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining = self.remaining.saturating_sub(1);
        super::nested(&mut *self.de, |codec| seed.deserialize(codec)).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, WireError> {
        super::nested(&mut *self.de, |codec| seed.deserialize(codec))
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.remaining)
    }
}

struct WireEnum<'a, 'de> {
    de: &'a mut WireDeserializer<'de>,
}

impl<'de> EnumAccess<'de> for WireEnum<'_, 'de> {
    type Error = WireError;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), WireError> {
        let variant_index = self.de.read_varint_u64()?;
        let index = u32::try_from(variant_index)
            .map_err(|error| WireError::new(format!("enum variant out of range: {error}")))?;
        let val = seed.deserialize(VariantIndex(index))?;
        Ok((val, self))
    }
}

impl<'de> VariantAccess<'de> for WireEnum<'_, 'de> {
    type Error = WireError;

    fn unit_variant(self) -> Result<(), WireError> {
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, WireError> {
        super::nested(&mut *self.de, |codec| seed.deserialize(codec))
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, WireError> {
        de::Deserializer::deserialize_tuple(&mut *self.de, len, visitor)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, WireError> {
        de::Deserializer::deserialize_tuple(&mut *self.de, fields.len(), visitor)
    }
}

struct VariantIndex(u32);

impl<'de> Deserializer<'de> for VariantIndex {
    type Error = WireError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, WireError> {
        visitor.visit_u32(self.0)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}
