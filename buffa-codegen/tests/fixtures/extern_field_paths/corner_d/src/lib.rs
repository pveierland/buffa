//! Corner D: views on, json on. Exercises owned encode/decode + view
//! decode + view→owned conversion + serde JSON round-trip simultaneously
//! through the brand contract.

#![allow(unused_imports, dead_code)]

#[allow(clippy::derivable_impls, clippy::match_single_binding)]
pub mod example {
    buffa::include_proto!("example");
}

#[cfg(test)]
mod tests {
    use super::example::{__buffa::view::MsgView, Msg};
    use buffa::{Message as _, MessageView as _};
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
    fn view_round_trip_via_owned() {
        let original = sample();
        let bytes = original.encode_to_vec();
        let view = MsgView::decode_view(&bytes).expect("decode_view");
        let owned: Msg = view.to_owned_message().expect("to_owned_message");
        assert_eq!(original, owned);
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
}

#[allow(clippy::derivable_impls, clippy::match_single_binding)]
pub mod defaults {
    buffa::include_proto!("defaults");
}

#[cfg(test)]
mod integration {
    use super::{defaults::Required, example::Msg};
    use buffa::{LazyMessageView, Message, MessageView};
    use extern_brand::{Foo, Idx};

    #[test]
    fn required_brand_defaults_and_clear_preserve_proto_defaults() {
        let mut msg = Required::default();
        assert_eq!(msg.path, Foo::from("initial"));
        assert_eq!(msg.idx, Idx(42));
        msg.path = Foo::from("changed");
        msg.idx = Idx(7);
        msg.clear();
        assert_eq!(msg, Required::default());
        let decoded = Required::decode_from_slice(&msg.encode_to_vec()).unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn branded_eager_view_json_and_lazy_view_roundtrip() {
        let msg = Msg {
            path: Foo::from("hello"),
            idx: Idx(7),
            ..Default::default()
        };
        let bytes = msg.encode_to_vec();
        let view = super::example::__buffa::view::MsgView::decode_view(&bytes).unwrap();
        let json = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<Msg>(&json).unwrap(), msg);
        let lazy = super::example::__buffa::lazy_view::MsgLazyView::decode_lazy(&bytes).unwrap();
        assert_eq!(lazy.to_owned_message().unwrap(), msg);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scalar<T>(pub T);
impl<T> From<T> for Scalar<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}
impl<T> AsRef<T> for Scalar<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}
pub mod floats {
    buffa::include_proto!("floats");
}

#[cfg(test)]
mod float_tests {
    use super::{floats::Values, Scalar};
    use buffa::{Message, MessageView};

    #[test]
    fn branded_negative_zero_has_owned_view_json_parity() {
        let msg = Values {
            f: Scalar(-0.0),
            d: Scalar(-0.0),
            ..Default::default()
        };
        let bytes = msg.encode_to_vec();
        let view = super::floats::__buffa::view::ValuesView::decode_view(&bytes).unwrap();
        let json = serde_json::to_string(&msg).unwrap();
        assert_eq!(json, serde_json::to_string(&view).unwrap());
        let decoded: Values = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.f.0.to_bits(), (-0.0f32).to_bits());
        assert_eq!(decoded.d.0.to_bits(), (-0.0f64).to_bits());
        assert_eq!(serde_json::to_string(&Values::default()).unwrap(), "{}");
    }
}
