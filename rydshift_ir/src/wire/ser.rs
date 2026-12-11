//! Binary `serde::Serializer` implementation.

use serde::{Serialize, Serializer, ser};

use super::WireError;

pub(super) struct WireSerializer<'a> {
    pub(super) out: &'a mut Vec<u8>,
    pub(super) depth: u32,
}

impl super::Nesting for WireSerializer<'_> {
    fn depth(&mut self) -> &mut u32 {
        &mut self.depth
    }
}

impl WireSerializer<'_> {
    fn write_varint_u64(&mut self, mut value: u64) {
        loop {
            let low = u8::try_from(value & 0x7f).unwrap_or(0);
            value >>= 7;
            if value == 0 {
                self.out.push(low);
                break;
            }
            self.out.push(low | 0x80);
        }
    }

    fn write_varint_u128(&mut self, mut value: u128) {
        loop {
            let low = u8::try_from(value & 0x7f).unwrap_or(0);
            value >>= 7;
            if value == 0 {
                self.out.push(low);
                break;
            }
            self.out.push(low | 0x80);
        }
    }

    fn write_usize(&mut self, value: usize) -> Result<(), WireError> {
        let wide = u64::try_from(value)
            .map_err(|error| WireError::new(format!("length exceeds u64: {error}")))?;
        self.write_varint_u64(wide);
        Ok(())
    }
}

fn zigzag_i64(value: i64) -> u64 {
    let bits = u64::from_ne_bytes(value.to_ne_bytes());
    (bits << 1) ^ if value < 0 { u64::MAX } else { 0 }
}

fn zigzag_i128(value: i128) -> u128 {
    let bits = u128::from_ne_bytes(value.to_ne_bytes());
    (bits << 1) ^ if value < 0 { u128::MAX } else { 0 }
}

impl Serializer for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn is_human_readable(&self) -> bool {
        false
    }

    fn serialize_bool(self, value: bool) -> Result<(), WireError> {
        self.out.push(u8::from(value));
        Ok(())
    }

    fn serialize_i8(self, value: i8) -> Result<(), WireError> {
        self.out.push(u8::from_ne_bytes(value.to_ne_bytes()));
        Ok(())
    }

    fn serialize_i16(self, value: i16) -> Result<(), WireError> {
        self.write_varint_u64(zigzag_i64(i64::from(value)));
        Ok(())
    }

    fn serialize_i32(self, value: i32) -> Result<(), WireError> {
        self.write_varint_u64(zigzag_i64(i64::from(value)));
        Ok(())
    }

    fn serialize_i64(self, value: i64) -> Result<(), WireError> {
        self.write_varint_u64(zigzag_i64(value));
        Ok(())
    }

    fn serialize_i128(self, value: i128) -> Result<(), WireError> {
        self.write_varint_u128(zigzag_i128(value));
        Ok(())
    }

    fn serialize_u8(self, value: u8) -> Result<(), WireError> {
        self.out.push(value);
        Ok(())
    }

    fn serialize_u16(self, value: u16) -> Result<(), WireError> {
        self.write_varint_u64(u64::from(value));
        Ok(())
    }

    fn serialize_u32(self, value: u32) -> Result<(), WireError> {
        self.write_varint_u64(u64::from(value));
        Ok(())
    }

    fn serialize_u64(self, value: u64) -> Result<(), WireError> {
        self.write_varint_u64(value);
        Ok(())
    }

    fn serialize_u128(self, value: u128) -> Result<(), WireError> {
        self.write_varint_u128(value);
        Ok(())
    }

    fn serialize_f32(self, value: f32) -> Result<(), WireError> {
        self.out.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn serialize_f64(self, value: f64) -> Result<(), WireError> {
        self.out.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn serialize_char(self, value: char) -> Result<(), WireError> {
        self.write_varint_u64(u64::from(u32::from(value)));
        Ok(())
    }

    fn serialize_str(self, value: &str) -> Result<(), WireError> {
        self.write_usize(value.len())?;
        self.out.extend_from_slice(value.as_bytes());
        Ok(())
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<(), WireError> {
        self.write_usize(value.len())?;
        self.out.extend_from_slice(value);
        Ok(())
    }

    fn serialize_none(self) -> Result<(), WireError> {
        self.out.push(0);
        Ok(())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), WireError> {
        self.out.push(1);
        super::nested(self, |codec| value.serialize(codec))
    }

    fn serialize_unit(self) -> Result<(), WireError> {
        Ok(())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<(), WireError> {
        Ok(())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
    ) -> Result<(), WireError> {
        self.write_varint_u64(u64::from(variant_index));
        Ok(())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<(), WireError> {
        super::nested(self, |codec| value.serialize(codec))
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        value: &T,
    ) -> Result<(), WireError> {
        self.write_varint_u64(u64::from(variant_index));
        super::nested(self, |codec| value.serialize(codec))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, WireError> {
        let len = len.ok_or_else(|| WireError::new("sequence without known length"))?;
        self.write_usize(len)?;
        Ok(self)
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, WireError> {
        Ok(self)
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, WireError> {
        Ok(self)
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, WireError> {
        self.write_varint_u64(u64::from(variant_index));
        Ok(self)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, WireError> {
        let len = len.ok_or_else(|| WireError::new("map without known length"))?;
        self.write_usize(len)?;
        Ok(self)
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, WireError> {
        Ok(self)
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, WireError> {
        self.write_varint_u64(u64::from(variant_index));
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeTuple for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeTupleStruct for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeTupleVariant for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeMap for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| key.serialize(codec))
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeStruct for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}

impl ser::SerializeStructVariant for &mut WireSerializer<'_> {
    type Ok = ();
    type Error = WireError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), WireError> {
        super::nested(&mut **self, |codec| value.serialize(codec))
    }

    fn end(self) -> Result<(), WireError> {
        Ok(())
    }
}
