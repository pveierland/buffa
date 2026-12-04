//! Oneof corner: views on, JSON on, with extern_field_paths on a string
//! variant (with view_path) and a numeric variant. Exercises every branded
//! oneof codepath end-to-end: binary encode/decode, JSON serialize +
//! deserialize, view encode + size, and view→owned conversion through the
//! brand `From` impls.

#![deny(unused_imports)]

#[allow(clippy::derivable_impls, clippy::match_single_binding)]
pub mod example_oneof {
    include!(concat!(env!("OUT_DIR"), "/example_oneof.rs"));
}

pub mod shapes {
    include!(concat!(env!("OUT_DIR"), "/shapes.rs"));
}

// Repeated owned brands retain the fork's documented serde requirement;
// borrowed FooRef deliberately has no serde implementation.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
/// Owned repeated-string brand; borrowed FooRef intentionally does not implement serde.
pub struct RepeatedFoo(pub String);

impl From<String> for RepeatedFoo {
    fn from(value: String) -> Self {
        Self(value)
    }
}
impl AsRef<String> for RepeatedFoo {
    fn as_ref(&self) -> &String {
        &self.0
    }
}
impl From<&extern_brand::FooRef<'_>> for RepeatedFoo {
    fn from(value: &extern_brand::FooRef<'_>) -> Self {
        Self(value.0.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::example_oneof::__buffa::oneof::msg::Kind;
    use super::example_oneof::Msg;
    use buffa::Message as _;
    use extern_brand::{Foo, Idx};

    #[test]
    fn string_variant_owned_binary_round_trip() {
        let original = Msg {
            kind: Some(Kind::Subpath(Foo::from(String::from("hello/world")))),
            ..Default::default()
        };
        let bytes = original.encode_to_vec();
        let decoded = Msg::decode_from_slice(&bytes).expect("decode");
        assert_eq!(original, decoded);
    }

    #[test]
    fn numeric_variant_owned_binary_round_trip() {
        let original = Msg {
            kind: Some(Kind::Index(Idx::from(42))),
            ..Default::default()
        };
        let bytes = original.encode_to_vec();
        let decoded = Msg::decode_from_slice(&bytes).expect("decode");
        assert_eq!(original, decoded);
    }

    #[test]
    fn string_variant_json_round_trip() {
        let original = Msg {
            kind: Some(Kind::Subpath(Foo::from(String::from("hello/world")))),
            ..Default::default()
        };
        let json = serde_json::to_string(&original).expect("serialize");
        let decoded: Msg = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(original, decoded);
    }

    #[test]
    fn numeric_variant_json_round_trip() {
        let original = Msg {
            kind: Some(Kind::Index(Idx::from(42))),
            ..Default::default()
        };
        let json = serde_json::to_string(&original).expect("serialize");
        let decoded: Msg = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(original, decoded);
    }

    #[test]
    fn branded_oneof_eager_lazy_and_json_keep_presence() {
        use super::example_oneof::__buffa::{lazy_view::MsgLazyView, view::MsgView};
        use buffa::{LazyMessageView, MessageView, ViewEncode};

        for kind in [
            Kind::Subpath(Foo::from("hello/world")),
            Kind::Subpath(Foo::from("")),
            Kind::Index(Idx(42)),
            Kind::Index(Idx(0)),
        ] {
            let original = Msg {
                kind: Some(kind),
                ..Default::default()
            };
            let bytes = original.encode_to_vec();
            let expected_json = serde_json::to_value(&original).unwrap();
            let eager = MsgView::decode_view(&bytes).unwrap();
            assert_eq!(eager.to_owned_message().unwrap(), original);
            assert_eq!(eager.encode_to_vec(), bytes);
            assert_eq!(serde_json::to_value(&eager).unwrap(), expected_json);
            let lazy = MsgLazyView::decode_lazy(&bytes).unwrap();
            assert_eq!(lazy.to_owned_message().unwrap(), original);
            assert_eq!(lazy.encode_to_vec(), bytes);
            assert_eq!(serde_json::to_value(&lazy).unwrap(), expected_json);
        }
    }

    #[test]
    fn optional_and_repeated_string_views_do_not_require_serde_on_the_view_brand() {
        use super::shapes::{
            __buffa::{lazy_view::ShapesLazyView, view::ShapesView},
            Shapes,
        };
        use buffa::{LazyMessageView, MessageView, ViewEncode};
        for original in [
            Shapes::default(),
            Shapes {
                optional_path: Some(Foo::from("")),
                paths: vec![
                    super::RepeatedFoo(String::new()),
                    super::RepeatedFoo("second".into()),
                ],
                ..Default::default()
            },
        ] {
            let bytes = original.encode_to_vec();
            let expected_json = serde_json::to_value(&original).unwrap();
            let eager = ShapesView::decode_view(&bytes).unwrap();
            assert_eq!(eager.to_owned_message().unwrap(), original);
            assert_eq!(eager.encode_to_vec(), bytes);
            assert_eq!(serde_json::to_value(&eager).unwrap(), expected_json);
            let lazy = ShapesLazyView::decode_lazy(&bytes).unwrap();
            assert_eq!(lazy.to_owned_message().unwrap(), original);
            assert_eq!(lazy.encode_to_vec(), bytes);
            assert_eq!(serde_json::to_value(&lazy).unwrap(), expected_json);
        }
    }
}
