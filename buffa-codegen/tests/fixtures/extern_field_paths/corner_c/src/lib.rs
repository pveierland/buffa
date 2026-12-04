//! Corner C: views off, json on. Exercises owned encode/decode and serde
//! JSON round-trip through the brand contract.

#![allow(unused_imports, dead_code)]

#[allow(clippy::derivable_impls, clippy::match_single_binding)]
pub mod example {
    buffa::include_proto!("example");
}

/// Existing serde-capable brand; no buffa-specific JSON trait is required.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SerdeNumber(pub u32);

impl From<u32> for SerdeNumber {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl AsRef<u32> for SerdeNumber {
    fn as_ref(&self) -> &u32 {
        &self.0
    }
}

/// Numeric brand without serde, to exercise only the documented codec traits.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Numeric<T>(pub T);

impl<T> From<T> for Numeric<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

impl<T> AsRef<T> for Numeric<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

pub mod repeated_json {
    buffa::include_proto!("repeated_json");
}

#[cfg(test)]
mod tests {
    use super::example::Msg;
    use buffa::Message as _;
    use extern_brand::{Foo, Idx};

    fn sample() -> Msg {
        Msg {
            path: Foo::from(String::from("hello")),
            idx: Idx::from(7),
            opt_path: Some(Foo::from(String::from("world"))),
            opt_idx: Some(Idx::from(13)),
            ..Default::default()
        }
    }

    #[test]
    fn owned_round_trips_through_extern_brand() {
        let original = sample();
        let bytes = original.encode_to_vec();
        let decoded = Msg::decode_from_slice(&bytes).expect("decode");
        assert_eq!(original, decoded);
    }

    #[test]
    fn json_round_trips_through_extern_brand() {
        let original = sample();
        let json = serde_json::to_string(&original).expect("serialize");
        let decoded: Msg = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(original, decoded);
    }

    #[test]
    fn json_skips_implicit_presence_defaults() {
        // Default-valued implicit-presence fields should be omitted from JSON
        // output (proto3 JSON skip-default rule). Explicit-presence Option::None
        // fields should also be omitted.
        let msg = Msg::default();
        let json = serde_json::to_string(&msg).expect("serialize");
        assert!(
            !json.contains("\"path\""),
            "default implicit string should be omitted: {json}"
        );
        assert!(
            !json.contains("\"idx\""),
            "default implicit numeric should be omitted: {json}"
        );
        assert!(
            !json.contains("\"opt_path\"") && !json.contains("\"optPath\""),
            "unset optional string should be omitted: {json}"
        );
        assert!(
            !json.contains("\"opt_idx\"") && !json.contains("\"optIdx\""),
            "unset optional numeric should be omitted: {json}"
        );
    }

    #[test]
    fn repeated_brands_parse_proto_json_numeric_forms() {
        use super::{repeated_json::Values, Numeric, SerdeNumber};
        let value: Values = serde_json::from_str(
            r#"{"ids":[0,"42",1e2,"2e2",4294967295],"signed32":["-12",-1e2],"signed64":["-9223372036854775808"],"unsigned64":["18446744073709551615"],"floats":["Infinity","-Infinity",1.5],"doubles":["NaN",-0.0]}"#,
        )
        .unwrap();
        assert_eq!(value.ids, [0, 42, 100, 200, u32::MAX].map(SerdeNumber));
        assert_eq!(value.signed32, [Numeric(-12), Numeric(-100)]);
        assert_eq!(value.signed64, [Numeric(i64::MIN)]);
        assert_eq!(value.unsigned64, [Numeric(u64::MAX)]);
        assert_eq!(
            value.floats,
            [
                Numeric(f32::INFINITY),
                Numeric(f32::NEG_INFINITY),
                Numeric(1.5)
            ]
        );
        assert!(value.doubles[0].0.is_nan());
        assert_eq!(value.doubles[1].0.to_bits(), (-0.0f64).to_bits());

        let json = serde_json::to_value(&value).unwrap();
        assert_eq!(json["ids"], serde_json::json!([0, 42, 100, 200, u32::MAX]));
        assert_eq!(json["signed64"], serde_json::json!([i64::MIN.to_string()]));
        assert_eq!(
            json["unsigned64"],
            serde_json::json!([u64::MAX.to_string()])
        );
        assert_eq!(
            json["floats"],
            serde_json::json!(["Infinity", "-Infinity", 1.5])
        );
        assert_eq!(json["doubles"][0], "NaN");
    }

    #[test]
    fn repeated_numeric_json_rejects_null_elements_and_invalid_integers() {
        use super::repeated_json::Values;
        for field in [
            "ids",
            "signed32",
            "signed64",
            "unsigned64",
            "floats",
            "doubles",
        ] {
            assert!(
                serde_json::from_value::<Values>(serde_json::json!({ field: [null] })).is_err()
            );
            assert_eq!(
                serde_json::from_value::<Values>(serde_json::json!({ field: null })).unwrap(),
                Values::default()
            );
        }
        for bad in [
            serde_json::json!(-1),
            serde_json::json!(1.5),
            serde_json::json!("4294967296"),
            serde_json::json!("1.5"),
        ] {
            assert!(serde_json::from_value::<Values>(serde_json::json!({"ids": [bad]})).is_err());
        }
    }

    #[test]
    fn repeated_brands_work_with_custom_oneof_deserializer() {
        use super::{repeated_json::WithOneof, SerdeNumber};
        let value: WithOneof =
            serde_json::from_str(r#"{"ids":["42",1e2],"label":"chosen"}"#).unwrap();
        assert_eq!(value.ids, [SerdeNumber(42), SerdeNumber(100)]);
        assert_eq!(
            serde_json::to_value(&value).unwrap(),
            serde_json::json!({"ids": [42, 100], "label": "chosen"})
        );
        assert!(serde_json::from_str::<WithOneof>(r#"{"ids":[null]}"#).is_err());
    }
}
