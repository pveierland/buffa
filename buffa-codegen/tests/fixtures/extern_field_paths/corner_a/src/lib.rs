//! Corner A: views off, json off. Exercises owned-side encode/decode/clear
//! through the brand contract.

#![allow(unused_imports, dead_code)]

#[allow(clippy::derivable_impls, clippy::match_single_binding)]
pub mod example {
    buffa::include_proto!("example");
}

/// Numeric brand deliberately lacking `Copy` or primitive deref coercions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Number(pub u32);

impl From<u32> for Number {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl AsRef<u32> for Number {
    fn as_ref(&self) -> &u32 {
        &self.0
    }
}

pub mod repeated {
    buffa::include_proto!("repeated");
}

#[cfg(test)]
mod tests {
    use super::example::Msg;
    use super::repeated::{Items, PlainItems};
    use super::Number;
    use buffa::bytes::Buf;
    use buffa::Message as _;
    use extern_brand::{Foo, Idx};

    #[test]
    fn owned_round_trips_through_extern_brand() {
        let original = Msg {
            path: Foo::from(String::from("hello")),
            idx: Idx::from(7),
            opt_path: Some(Foo::from(String::from("world"))),
            opt_idx: Some(Idx::from(13)),
            ..Default::default()
        };
        let bytes = original.encode_to_vec();
        let decoded = Msg::decode_from_slice(&bytes).expect("decode");
        assert_eq!(original, decoded);
    }

    #[test]
    fn clear_resets_extern_fields_to_brand_default() {
        let mut msg = Msg {
            path: Foo::from(String::from("not empty")),
            idx: Idx::from(42),
            opt_path: Some(Foo::from(String::from("filled"))),
            opt_idx: Some(Idx::from(99)),
            ..Default::default()
        };
        msg.clear();
        assert_eq!(msg.path, Foo::default());
        assert_eq!(msg.idx, Idx::default());
        assert!(msg.opt_path.is_none());
        assert!(msg.opt_idx.is_none());
    }

    fn repeated_sample() -> Items {
        Items {
            packed_indices: [0, 1, 127, 128, u32::MAX].map(Number).to_vec(),
            unpacked_indices: [0, 128, u32::MAX].map(Number).to_vec(),
            fixed_indices: [0, 1, u32::MAX].map(Number).to_vec(),
            paths: ["", "hello", "日本語"].map(Foo::from).to_vec(),
            ..Default::default()
        }
    }

    #[test]
    fn repeated_brands_preserve_wire_bytes_and_decode_both_buffer_shapes() {
        let original = repeated_sample();
        let plain = PlainItems {
            packed_indices: vec![0, 1, 127, 128, u32::MAX],
            unpacked_indices: vec![0, 128, u32::MAX],
            fixed_indices: vec![0, 1, u32::MAX],
            paths: ["", "hello", "日本語"].map(String::from).to_vec(),
            ..Default::default()
        };
        let bytes = original.encode_to_vec();
        assert_eq!(bytes, plain.encode_to_vec());
        assert_eq!(Items::decode_from_slice(&bytes).unwrap(), original);

        // Split inside the packed uint32 payload to exercise fragmented decoding.
        let mut fragmented = bytes[..4].chain(&bytes[4..]);
        assert_eq!(Items::decode(&mut fragmented).unwrap(), original);
    }

    #[test]
    fn repeated_brands_accept_alternate_packed_encodings() {
        // Field 1 is declared packed but arrives unpacked; field 2 is declared
        // unpacked but arrives packed. Field 3 arrives as unpacked fixed32.
        let bytes = [0x08, 0x80, 0x01, 0x12, 0x02, 0x80, 0x01, 0x1d, 7, 0, 0, 0];
        let decoded = Items::decode_from_slice(&bytes).unwrap();
        assert_eq!(decoded.packed_indices, [Number(128)]);
        assert_eq!(decoded.unpacked_indices, [Number(128)]);
        assert_eq!(decoded.fixed_indices, [Number(7)]);
    }

    #[test]
    fn repeated_brands_round_trip_text_and_append_on_merge() {
        let original = repeated_sample();
        let text = buffa::text::encode_to_string(&original);
        assert_eq!(
            buffa::text::decode_from_str::<Items>(&text).unwrap(),
            original
        );

        let mut merged = Items::default();
        buffa::text::merge_from_str(
            &mut merged,
            "packed_indices: [0, 128] fixed_indices: 7 paths: ['a', 'b']",
        )
        .unwrap();
        buffa::text::merge_from_str(&mut merged, "packed_indices: 9 paths: 'c'").unwrap();
        assert_eq!(merged.packed_indices, [Number(0), Number(128), Number(9)]);
        assert_eq!(merged.fixed_indices, [Number(7)]);
        assert_eq!(
            merged.paths,
            [Foo::from("a"), Foo::from("b"), Foo::from("c")]
        );
        merged.clear();
        assert_eq!(merged, Items::default());
    }

    #[test]
    fn singular_brands_round_trip_text() {
        let original = Msg {
            path: Foo::from("hello"),
            idx: Idx(7),
            opt_path: Some(Foo::from("world")),
            opt_idx: Some(Idx(13)),
            ..Default::default()
        };
        let text = buffa::text::encode_to_string(&original);
        assert_eq!(
            buffa::text::decode_from_str::<Msg>(&text).unwrap(),
            original
        );
    }
}
