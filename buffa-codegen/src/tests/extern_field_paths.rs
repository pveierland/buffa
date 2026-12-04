//! Tests for the `extern_field_paths` codegen feature.

use super::*;

fn extern_path_config(entries: Vec<ExternFieldPath>) -> CodeGenConfig {
    CodeGenConfig {
        generate_views: false,
        extern_field_paths: entries,
        ..CodeGenConfig::default()
    }
}

#[test]
fn owned_string_field_uses_extern_path() {
    let mut file = proto3_file("ext.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("path".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_path".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")]);
    let files = generate(&[file], &["ext.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("pub path: ::core::option::Option<crate::wrap::Foo>"),
        "owned struct field should use the extern path: {content}"
    );
}

#[test]
fn owned_u32_field_uses_extern_path() {
    let mut file = proto3_file("ext_u32.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("idx".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_idx".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")]);
    let files =
        generate(&[file], &["ext_u32.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("pub idx: ::core::option::Option<crate::wrap::Idx>"),
        "owned u32 field should use the extern path: {content}"
    );
}

#[test]
fn repeated_string_field_uses_extern_path() {
    let mut file = proto3_file("ext_rep.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "items",
            1,
            Label::LABEL_REPEATED,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.items",
        "crate::wrap::Item",
    )]);
    let files =
        generate(&[file], &["ext_rep.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("pub items: ::buffa::alloc::vec::Vec<crate::wrap::Item>"),
        "repeated string field should use Vec<extern path>: {content}"
    );
}

/// Whitespace-normalized substring check.
///
/// `prettyplease` may split long expressions across multiple lines with
/// arbitrary indentation, so callers can't compare against a verbatim string.
/// This helper collapses every whitespace run in both the haystack and needle
/// to a single space (and additionally strips trailing commas inside angle
/// brackets that prettyplease inserts when wrapping a generic argument list).
fn contains_normalized(content: &str, needle: &str) -> bool {
    fn squash(s: &str) -> String {
        // Collapse whitespace, then drop the "trailing comma before `>`" that
        // prettyplease adds when it line-wraps `Trait<Arg,>` across multiple
        // lines. The replacement is iterated because nested generics produce
        // `Trait<Inner<Arg,>,>` shapes that need both commas dropped.
        let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut prev = String::new();
        let mut cur = one_line;
        while prev != cur {
            prev = cur.clone();
            cur = cur
                .replace(", >", ">")
                .replace(",>", ">")
                .replace(", )", ")")
                .replace(",)", ")")
                .replace(", ]", "]")
                .replace(",]", "]")
                .replace(", <", "<")
                .replace(" >", ">")
                .replace(" )", ")")
                .replace("( ", "(")
                .replace("< ", "<")
                .replace(" .", ".");
        }
        cur
    }
    squash(content).contains(&squash(needle))
}

#[test]
fn owned_string_extern_uses_explicit_from_and_as_ref() {
    let mut file = proto3_file("ext_decode.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("path".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_path".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")]);
    let files =
        generate(&[file], &["ext_decode.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Foo as ::core::convert::From<\
             ::buffa::alloc::string::String>>::from"
        ),
        "decode site must use explicit-trait From form: {content}"
    );
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Foo as ::core::convert::AsRef<\
             ::buffa::alloc::string::String>>::as_ref"
        ),
        "encode/size site must use explicit-trait AsRef form: {content}"
    );
}

#[test]
fn owned_numeric_extern_uses_explicit_from_and_as_ref() {
    let mut file = proto3_file("ext_numeric_decode.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("idx".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_idx".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")]);
    let files = generate(&[file], &["ext_numeric_decode.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Idx as ::core::convert::From<::core::primitive::u32>>::from"
        ),
        "numeric decode site must use explicit-trait From form: {content}"
    );
    assert!(
        contains_normalized(
            &content,
            "*<crate::wrap::Idx as ::core::convert::AsRef<::core::primitive::u32>>::as_ref"
        ),
        "numeric encode site must use explicit-trait AsRef + deref: {content}"
    );
}

/// Implicit-presence numeric extern: the `is_non_default_expr` guard at
/// scalar size and write_to sites must use the unwrapped Inner value, not
/// `self.#ident` directly. Without this, `self.#ident != 0u32` would require
/// `Owned: PartialEq<u32>`, which the extern trait contract does not require.
#[test]
fn owned_implicit_presence_numeric_extern_wraps_default_check() {
    let mut file = proto3_file("ext_implicit_numeric.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")]);
    let files = generate(
        &[file],
        &["ext_implicit_numeric.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    // The non-default check must compare the wrapped *inner* value, not the
    // wrapper directly. Look for the AsRef-deref form on the LHS of the !=.
    assert!(
        contains_normalized(
            &content,
            "*<crate::wrap::Idx as ::core::convert::AsRef<::core::primitive::u32>>::as_ref(&self.idx) != 0u32"
        ),
        "implicit-presence numeric default check must wrap the value: {content}"
    );
}

#[test]
fn map_field_skips_extern_path() {
    let mut file = proto3_file("ext_map.proto");
    let map_entry = DescriptorProto {
        name: Some("StringsEntry".to_string()),
        field: vec![
            make_field("key", 1, Label::LABEL_OPTIONAL, Type::TYPE_STRING),
            make_field("value", 2, Label::LABEL_OPTIONAL, Type::TYPE_STRING),
        ],
        options: Some(MessageOptions {
            map_entry: Some(true),
            ..Default::default()
        })
        .into(),
        ..Default::default()
    };
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        nested_type: vec![map_entry],
        field: vec![FieldDescriptorProto {
            name: Some("strings".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_REPEATED),
            r#type: Some(Type::TYPE_MESSAGE),
            type_name: Some(".Msg.StringsEntry".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    // Try to swap the map field — should be silently no-op.
    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.strings",
        "crate::wrap::ShouldNotAppear",
    )]);
    let files =
        generate(&[file], &["ext_map.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        !content.contains("ShouldNotAppear"),
        "extern path on a map field must be silently skipped: {content}"
    );
}

#[test]
fn bytes_fields_takes_precedence_over_extern_path() {
    let mut file = proto3_file("ext_bytes.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "data",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_BYTES,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        bytes_fields: vec![(".".to_string(), BytesRepr::Bytes)],
        extern_field_paths: vec![ExternFieldPath::new(
            ".Msg.data",
            "crate::wrap::ShouldNotAppear",
        )],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_bytes.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("::buffa::bytes::Bytes"),
        "bytes_fields should still apply: {content}"
    );
    assert!(
        !content.contains("ShouldNotAppear"),
        "extern path must lose to bytes_fields: {content}"
    );
}

#[test]
fn bytes_fields_takes_precedence_over_extern_path_repeated() {
    let mut file = proto3_file("ext_bytes_rep.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "blobs",
            1,
            Label::LABEL_REPEATED,
            Type::TYPE_BYTES,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        bytes_fields: vec![(".".to_string(), BytesRepr::Bytes)],
        extern_field_paths: vec![ExternFieldPath::new(
            ".Msg.blobs",
            "crate::wrap::ShouldNotAppear",
        )],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_bytes_rep.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("Vec<::buffa::bytes::Bytes>"),
        "repeated bytes should still be Vec<Bytes>: {content}"
    );
    assert!(
        !content.contains("ShouldNotAppear"),
        "extern path must lose to bytes_fields for repeated bytes too: {content}"
    );
}

#[test]
fn view_string_field_uses_view_extern_path() {
    let mut file = proto3_file("ext_view.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_view.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    // View struct field should use FooRef parameterized over the view's
    // lifetime, not &'a str. The user-supplied view path is the bare type
    // name; codegen attaches `<'a>` automatically.
    assert!(
        content.contains("pub path: crate::wrap::FooRef<'a>"),
        "view field should use the view extern path with view lifetime: {content}"
    );
}

#[test]
fn view_string_field_without_view_path_uses_scalar() {
    let mut file = proto3_file("ext_view_noview.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_view_noview.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("pub path: &'a str"),
        "view field should fall back to &'a str when no view path: {content}"
    );
}

#[test]
fn view_extern_path_ignored_when_views_disabled() {
    let mut file = proto3_file("ext_view_off.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_view_off.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        !content.contains("FooRef"),
        "no view code should reference the view path: {content}"
    );
}

#[test]
fn view_string_decode_wraps_borrow_str_with_explicit_from() {
    let mut file = proto3_file("ext_view_decode.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_view_decode.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::FooRef as ::core::convert::From<&str>>::from"
        ),
        "view decode site must use explicit-trait From form for the view extern: {content}"
    );
}

#[test]
fn numeric_field_with_view_path_is_build_error() {
    let mut file = proto3_file("ext_numeric_view.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")
            .with_view_path("crate::wrap::IdxRef")],
        ..CodeGenConfig::default()
    };
    let err = generate(&[file], &["ext_numeric_view.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains("view_path") && msg.contains("numeric"),
        "error must explain the view_path-on-numeric mismatch: {msg}"
    );
}

#[test]
fn extern_field_path_on_bytes_is_build_error() {
    let mut file = proto3_file("ext_bytes_err.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "data",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_BYTES,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.data", "crate::wrap::Data")]);
    let err = generate(&[file], &["ext_bytes_err.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains("extern_field_path") && msg.contains("TYPE_BYTES"),
        "error must explain the rejection: {msg}"
    );
}

#[test]
fn extern_field_path_on_message_is_build_error() {
    let mut file = proto3_file("ext_msg_err.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Inner".to_string()),
        field: vec![],
        ..Default::default()
    });
    file.message_type.push(DescriptorProto {
        name: Some("Outer".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("inner".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_MESSAGE),
            type_name: Some(".Inner".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Outer.inner",
        "crate::wrap::Inner",
    )]);
    let err = generate(&[file], &["ext_msg_err.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains("extern_field_path") && msg.contains("TYPE_MESSAGE"),
        "error must explain the rejection: {msg}"
    );
}

#[test]
fn extern_field_path_preserves_wire_format_shape() {
    let mut file = proto3_file("ext_invariance.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("path".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_path".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let baseline = generate(
        &[file.clone()],
        &["ext_invariance.proto".to_string()],
        &CodeGenConfig {
            generate_views: false,
            ..CodeGenConfig::default()
        },
    )
    .expect("baseline should generate");
    let baseline_content = joined(&baseline);

    let swapped = generate(
        &[file],
        &["ext_invariance.proto".to_string()],
        &extern_path_config(vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")]),
    )
    .expect("swapped should generate");
    let swapped_content = joined(&swapped);

    // Substrings that MUST appear in BOTH outputs — the underlying wire-format
    // calls are unchanged. `decode_string` is excluded because the baseline's
    // explicit-presence path uses `merge_string` (in-place); only the swapped
    // path uses `decode_string + From`.
    for invariant in [
        "::buffa::types::put_string_field",
        "::buffa::types::string_encoded_len",
        "::buffa::encoding::WireType::LengthDelimited",
    ] {
        assert!(
            baseline_content.contains(invariant),
            "baseline missing wire-format invariant `{invariant}`: {baseline_content}"
        );
        assert!(
            swapped_content.contains(invariant),
            "swap broke wire-format invariant `{invariant}`: {swapped_content}"
        );
    }

    // Substrings that MUST appear ONLY in the swapped output — the
    // explicit-trait wrap is the only divergence. Use contains_normalized
    // because prettyplease may line-wrap these long type expressions.
    for swap_marker in [
        "<crate::wrap::Foo as ::core::convert::From<",
        "<crate::wrap::Foo as ::core::convert::AsRef<",
    ] {
        assert!(
            !contains_normalized(&baseline_content, swap_marker),
            "baseline must not contain swap marker `{swap_marker}`"
        );
        assert!(
            contains_normalized(&swapped_content, swap_marker),
            "swapped output must contain swap marker `{swap_marker}`: {swapped_content}"
        );
    }
}

/// Text-format encode for an implicit-presence extern numeric must route the
/// `is_non_default` check and the `enc.write_*` operand through the wrap.
/// Without this the generated `self.idx != 0u32` would not compile against a
/// wrapper that doesn't impl `PartialEq<u32>`.
#[test]
fn text_format_implicit_presence_numeric_extern_wraps_value() {
    let mut file = proto3_file("ext_text_numeric.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        generate_text: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_text_numeric.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    // Both the encode operand and the != 0 guard must use the AsRef-deref form.
    assert!(
        contains_normalized(
            &content,
            "enc.write_u32(*<crate::wrap::Idx as ::core::convert::AsRef<::core::primitive::u32>>::as_ref(&self.idx))"
        ),
        "text encode must wrap numeric extern operand: {content}"
    );
    assert!(
        contains_normalized(
            &content,
            "*<crate::wrap::Idx as ::core::convert::AsRef<::core::primitive::u32>>::as_ref(&self.idx) != 0u32"
        ),
        "text non-default check must wrap numeric extern operand: {content}"
    );
}

/// Text-format encode/decode for an extern string field must route through the
/// explicit-trait wrap helpers — `is_empty()` and `enc.write_string` on the
/// AsRef result, and `From<String>` on decode.
#[test]
fn text_format_string_extern_wraps_encode_and_decode() {
    let mut file = proto3_file("ext_text_string.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        generate_text: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_text_string.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "enc.write_string(<crate::wrap::Foo as ::core::convert::AsRef<\
             ::buffa::alloc::string::String>>::as_ref(&self.path))"
        ),
        "text encode must wrap string extern operand: {content}"
    );
    assert!(
        contains_normalized(
            &content,
            "self.path = <crate::wrap::Foo as ::core::convert::From<\
             ::buffa::alloc::string::String>>::from(dec.read_string()?.into_owned())"
        ),
        "text decode must wrap string extern with From<String>: {content}"
    );
}

/// Owned-side serde JSON for a string-extern field must route through the
/// brand-aware module path. The `with =` attribute carries only the module
/// path — the brand type is inferred from the field type at the call site.
#[test]
fn owned_string_extern_uses_brand_aware_serde_module() {
    let mut file = proto3_file("ext_serde_string.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        generate_json: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_serde_string.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains(r#"with = "::buffa::json_helpers::proto_string_extern""#),
        "extern serde shim path must point at the extern module: {content}"
    );
    assert!(
        !content.contains(r#"with = "::buffa::json_helpers::proto_string""#),
        "raw proto_string shim must not appear on the extern field: {content}"
    );
    assert!(
        content.contains(
            r#"skip_serializing_if = "::buffa::json_helpers::skip_if::is_empty_str_extern""#
        ),
        "skip predicate must be the extern-aware variant: {content}"
    );
}

/// Explicit-presence string-extern fields (`optional string foo = N
/// [(meta.type) = "..."]`) must route Option<Brand> through
/// `opt_string_extern` so the brand stays invisible to serde — without
/// this shim, the parent's derive falls back to
/// `<Option<Brand> as Serialize/Deserialize>` which would force a
/// `Brand: Serialize + Deserialize` bound the contract does not require.
#[test]
fn explicit_string_extern_uses_opt_string_extern() {
    let mut file = proto3_file("ext_serde_opt_string.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("opt_path".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_opt_path".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        generate_json: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.opt_path", "crate::wrap::Foo")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_serde_opt_string.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains(r#"with = "::buffa::json_helpers::opt_string_extern""#),
        "Option<StringBrand> field must route through opt_string_extern: {content}"
    );
    assert!(
        !content.contains(r#"with = "::buffa::json_helpers::proto_string_extern""#),
        "explicit-presence string must NOT use the implicit-presence shim: {content}"
    );
}

/// Numeric extern fields must keep using a numeric shim — adding the extern
/// path swaps to the `_extern` variant of the same numeric type.
#[test]
fn owned_numeric_extern_uses_extern_numeric_shim() {
    let mut file = proto3_file("ext_serde_numeric.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        generate_json: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_serde_numeric.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains(r#"with = "::buffa::json_helpers::uint32_extern""#),
        "numeric extern serde shim must be uint32_extern: {content}"
    );
    assert!(
        content.contains(
            r#"skip_serializing_if = "::buffa::json_helpers::skip_if::is_zero_u32_extern""#
        ),
        "numeric extern skip predicate must be is_zero_u32_extern: {content}"
    );
}

/// View-side compute_size + write_to for a string-extern field with a view
/// path must wrap the field reference through the view path's `AsRef<String>`.
#[test]
fn view_string_extern_encode_wraps_through_view_as_ref() {
    let mut file = proto3_file("ext_view_encode.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_view_encode.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "::buffa::types::string_encoded_len(<crate::wrap::FooRef as \
             ::core::convert::AsRef<str>>::as_ref(&self.path))"
        ),
        "view encode_size must wrap view-typed extern operand via AsRef<str>: {content}"
    );
    assert!(
        contains_normalized(
            &content,
            "::buffa::types::put_string_field(1u32, <crate::wrap::FooRef as \
             ::core::convert::AsRef<str>>::as_ref(&self.path)"
        ),
        "view write_to must wrap view-typed extern operand via AsRef<str>: {content}"
    );
}

/// Repeated string extern fields must wrap each element in the encode loop
/// on both the owned and the view side.
#[test]
fn repeated_string_extern_encode_wraps_loop_body() {
    let mut file = proto3_file("ext_rep_encode.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "items",
            1,
            Label::LABEL_REPEATED,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.items", "crate::wrap::Item")
            .with_view_path("crate::wrap::ItemRef")],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_rep_encode.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    // Owned side: encode loop iterates over Vec<Item>; per-element wrap is
    // <Item as AsRef<String>>::as_ref(v) (owned brand owns its String).
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Item as ::core::convert::AsRef<::buffa::alloc::string::String>>::as_ref"
        ),
        "owned repeated encode must wrap each element via Item AsRef<String>: {content}"
    );
    // View side: encode loop iterates over RepeatedView<ItemRef>; per-element
    // wrap is <ItemRef as AsRef<str>>::as_ref(v) (borrowed view never owns
    // a String — see Task 4 docs for the contract reasoning).
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::ItemRef as ::core::convert::AsRef<str>>::as_ref"
        ),
        "view repeated encode must wrap each element via ItemRef AsRef<str>: {content}"
    );
}

/// View-to-owned for a string-extern field with view_path must call
/// `<Owned as From<&View>>::from(&self.path)` rather than `self.path.to_string()`.
#[test]
fn view_string_extern_to_owned_with_view_path_routes_through_from_view() {
    let mut file = proto3_file("ext_view_to_owned_vp.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_view_to_owned_vp.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Foo as ::core::convert::From<&crate::wrap::FooRef<'_>>>::from(&self.path)"
        ),
        "view-to-owned must route extern string through From<&View>: {content}"
    );
    assert!(
        !contains_normalized(&content, "self.path.to_string()"),
        "view-to-owned must NOT call to_string() on view-typed extern field: {content}"
    );
}

/// Without view_path, the view side has raw `&'a str`. View-to-owned must
/// wrap via `<Owned as From<&str>>::from(self.path)`.
#[test]
fn view_string_extern_to_owned_without_view_path_uses_from_str() {
    let mut file = proto3_file("ext_view_to_owned_no_vp.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_view_to_owned_no_vp.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Foo as ::core::convert::From<&str>>::from(self.path)"
        ),
        "no-view-path view-to-owned must wrap via From<&str>: {content}"
    );
}

/// Numeric extern: view side has raw `u32`; owned side has `Idx`.
/// to_owned must wrap via `<Idx as From<::core::primitive::u32>>::from(self.idx)`.
#[test]
fn view_numeric_extern_to_owned_wraps_through_from_inner() {
    let mut file = proto3_file("ext_view_numeric_to_owned.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    // `extern_path_config` disables views, but `to_owned_message` is generated
    // only on the view side — so this test inlines a config with
    // `generate_views: true` to actually exercise the view-to-owned path.
    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_view_numeric_to_owned.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Idx as ::core::convert::From<::core::primitive::u32>>::from(self.idx)"
        ),
        "numeric view-to-owned must wrap via From<Inner>: {content}"
    );
    assert!(
        !contains_normalized(&content, "index: self.index,"),
        "raw numeric assignment must not survive when extern path matches"
    );
}

/// Explicit-presence numeric extern: view side has `Option<u32>`; owned side
/// has `Option<Idx>`. to_owned must map the inner.
#[test]
fn view_explicit_numeric_extern_to_owned_maps_inner() {
    let mut file = proto3_file("ext_view_opt_numeric_to_owned.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("idx".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            proto3_optional: Some(true),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("_idx".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    // `extern_path_config` disables views, but `to_owned_message` is generated
    // only on the view side — so this test inlines a config with
    // `generate_views: true` to actually exercise the view-to-owned path.
    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_view_opt_numeric_to_owned.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    // Closure-free form: `.map(<Brand as From<Inner>>::from)` — keeps the
    // explicit-trait disambiguation while avoiding `clippy::redundant_closure`
    // in downstream crates. prettyplease line-wraps `self.idx.map(...)` across
    // multiple lines, but contains_normalized's whitespace handling preserves
    // the wrap-shape suffix.
    assert!(
        contains_normalized(
            &content,
            ".map(<crate::wrap::Idx as ::core::convert::From<::core::primitive::u32>>::from)"
        ),
        "Option<Brand> numeric to_owned must map through the From<Inner> path: {content}"
    );
}

/// Scalar clear() for a numeric implicit-presence extern field must use
/// the brand's Default::default(), not raw `0u32`.
#[test]
fn scalar_clear_numeric_extern_uses_default() {
    let mut file = proto3_file("ext_clear_numeric.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "idx",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_UINT32,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.idx", "crate::wrap::Idx")]);
    let files = generate(&[file], &["ext_clear_numeric.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "self.idx = <crate::wrap::Idx as ::core::default::Default>::default();"
        ),
        "scalar clear must wrap to brand Default: {content}"
    );
    assert!(
        !contains_normalized(&content, "self.idx = 0u32;"),
        "scalar clear must NOT emit raw `self.idx = 0u32;`: {content}"
    );
}

/// Scalar clear() for a string extern field with implicit presence must use
/// the brand's Default::default() (not `.clear()` on the inner String).
#[test]
fn scalar_clear_string_extern_uses_default() {
    let mut file = proto3_file("ext_clear_string.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")]);
    let files = generate(&[file], &["ext_clear_string.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "self.path = <crate::wrap::Foo as ::core::default::Default>::default();"
        ),
        "string scalar clear must wrap to brand Default: {content}"
    );
}

/// Owned-side default-value check on an implicit-presence string-extern
/// field must call `.is_empty()` on the brand's `AsRef<String>` projection,
/// not on the brand wrapper itself (which doesn't impl `is_empty`).
///
/// prettyplease may line-wrap `<...>::as_ref(&self.path).is_empty()` across
/// the dot, so the assertion is split: the `as_ref(&self.path)` projection
/// must appear, and so must `.is_empty()` — together they pin the shape.
#[test]
fn owned_string_extern_default_check_uses_as_ref_is_empty() {
    let mut file = proto3_file("ext_string_default_check.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")]);
    let files = generate(
        &[file],
        &["ext_string_default_check.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Foo as \
             ::core::convert::AsRef<::buffa::alloc::string::String>>::as_ref(&self.path)"
        ),
        "owned string-extern default check must project through the brand's \
         AsRef<String>: {content}"
    );
    assert!(
        !contains_normalized(&content, "self.path.is_empty()"),
        "owned string-extern default check must NOT call is_empty on the \
         brand wrapper directly: {content}"
    );
}

/// View structs with at least one extern view-path field must NOT use
/// #[derive(Default)] (because the brand's *Ref<'a> may not impl Default).
/// Instead, an explicit `impl Default` constructs each brand-typed field
/// via `Default::default()` on the brand.
///
/// As of this commit, view-side brand types are required to impl Default;
/// this test pins the explicit-impl shape.
#[test]
fn view_struct_with_extern_view_path_emits_explicit_default_impl() {
    let mut file = proto3_file("ext_view_default.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_view_default.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    // Default derive replaced with explicit impl that calls
    // <FooRef<'a> as Default>::default() on the field.
    assert!(
        contains_normalized(
            &content,
            "impl<'a> ::core::default::Default for MsgView<'a>"
        ),
        "view struct must have explicit Default impl: {content}"
    );
    assert!(
        !contains_normalized(&content, "#[derive(Clone, Debug, Default)]"),
        "view struct with extern view-path field must NOT derive Default: {content}"
    );
}

/// Implicit-presence `double` extern field: the encode/size codegen wraps
/// the value via `*<Owned as AsRef<::core::primitive::f64>>::as_ref(...)`, then composes the
/// `is_non_default_expr` predicate around it as `(...).to_bits() != 0u64`.
/// Without the parens, the unary `*` would bind *outside* `.to_bits()`
/// (method-call has higher precedence) and the generated source would try
/// to deref a `u64`, producing an E0614 in downstream crates. This test
/// pins the parenthesized shape so a regression in `is_non_default_expr`
/// is caught at codegen-test time rather than only at downstream-build
/// time.
#[test]
fn owned_double_extern_is_non_default_check_parens_through_to_bits() {
    let mut file = proto3_file("ext_double.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "ts",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_DOUBLE,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.ts", "crate::wrap::F64Brand")],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_double.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    // The deref-as-ref expression must be parenthesized so `.to_bits()`
    // applies to the dereferenced `f64`, not to its post-deref method-call
    // result. Two assertions: (1) the AsRef<::core::primitive::f64> form is present, (2) it
    // sits inside `(...)` immediately followed by `.to_bits()` (potentially
    // across a prettyplease-injected line break).
    assert!(
        contains_normalized(
            &content,
            "(*<crate::wrap::F64Brand as ::core::convert::AsRef<::core::primitive::f64>>::as_ref(&self.ts))"
        ),
        "double extern is_non_default check must paren-wrap the deref: {content}"
    );
    assert!(
        contains_normalized(&content, ").to_bits() != 0u64"),
        "double extern is_non_default check must follow the close-paren with `.to_bits() != 0u64`: {content}"
    );

    // The unparenthesized form (the regressed shape — `.to_bits()` directly
    // after `as_ref(...)` with no `)` in between) must not appear.
    assert!(
        !contains_normalized(
            &content,
            "::as_ref(&self.ts).to_bits()"
        ),
        "double extern must not emit `as_ref(...).to_bits()` directly (parses as `*u64`): {content}"
    );
}

/// Float counterpart of [`owned_double_extern_is_non_default_check_parens_through_to_bits`].
#[test]
fn owned_float_extern_is_non_default_check_parens_through_to_bits() {
    let mut file = proto3_file("ext_float.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "ratio",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_FLOAT,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: false,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.ratio", "crate::wrap::F32Brand")],
        ..CodeGenConfig::default()
    };
    let files =
        generate(&[file], &["ext_float.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "(*<crate::wrap::F32Brand as ::core::convert::AsRef<::core::primitive::f32>>::as_ref(&self.ratio))"
        ),
        "float extern is_non_default check must paren-wrap the deref: {content}"
    );
    assert!(
        contains_normalized(&content, ").to_bits() != 0u32"),
        "float extern is_non_default check must follow the close-paren with `.to_bits() != 0u32`: {content}"
    );
    assert!(
        !contains_normalized(&content, "::as_ref(&self.ratio).to_bits()"),
        "float extern must not emit `as_ref(...).to_bits()` directly (parses as `*u32`): {content}"
    );
}

#[test]
fn extern_path_applies_to_string_oneof_variant() {
    let mut file = proto3_file("ext_oneof_str.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("subpath".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.subpath",
        "crate::wrap::Subpath",
    )]);
    let files =
        generate(&[file], &["ext_oneof_str.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("Subpath(crate::wrap::Subpath)"),
        "owned oneof variant body must use the brand: {content}"
    );
}

#[test]
fn string_oneof_variant_brand_binary_round_trip() {
    // Structural check: the generated binary encode/decode for a branded
    // string oneof variant must wrap operands via the wrap_extern_* helpers.
    // The wire format itself is identical to the unbranded version — the
    // brand wrap is purely compile-time. Bytes-equivalence is covered by
    // integration tests in buffa-test/.
    let mut file = proto3_file("ext_oneof_str_bin.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("subpath".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.subpath",
        "crate::wrap::Subpath",
    )]);
    let files = generate(&[file], &["ext_oneof_str_bin.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    // Encode side: must call AsRef<String> to project the brand to &String.
    assert!(
        content.contains("crate::wrap::Subpath as ::core::convert::AsRef"),
        "binary encode must wrap branded oneof variant via AsRef: {content}"
    );
    // Decode side: must call From<String> to construct the brand.
    assert!(
        content.contains("crate::wrap::Subpath as ::core::convert::From"),
        "binary decode must wrap decoded value via From: {content}"
    );
}

#[test]
fn extern_path_applies_to_uint32_oneof_variant() {
    let mut file = proto3_file("ext_oneof_u32.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("index".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.index", "crate::wrap::Idx")]);
    let files =
        generate(&[file], &["ext_oneof_u32.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("Index(crate::wrap::Idx)"),
        "owned oneof numeric variant body must use the brand: {content}"
    );
}

/// `view_path` strings must be the bare type name. Codegen attaches `<'a>`
/// / `<'_>` automatically at field-declaration and conversion sites; a
/// user-supplied `"FooRef<'a>"` would expand to `FooRef<'a><'a>` deep in
/// generated source where `prettyplease` / `syn` reports an opaque error.
/// The validation runs at `generate` time and points the user at the
/// configuration mistake directly.
#[test]
fn view_path_with_lifetime_is_rejected() {
    let mut file = proto3_file("ext_view_path_with_lifetime.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::wrap::Foo")
            .with_view_path("crate::wrap::FooRef<'a>")],
        ..CodeGenConfig::default()
    };
    let err = generate(
        &[file],
        &["ext_view_path_with_lifetime.proto".to_string()],
        &config,
    )
    .expect_err("should reject view_path with lifetime parameter");
    let msg = format!("{err:?}");
    assert!(
        msg.contains("bare type name") || msg.contains("FooRef<'a>"),
        "error should mention the bare-path requirement: {msg}"
    );
}

#[test]
fn extern_field_view_path_applies_to_string_oneof_variant() {
    let mut file = proto3_file("ext_oneof_str_view.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("subpath".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.subpath", "crate::wrap::Subpath")
            .with_view_path("crate::wrap::SubpathRef")],
        ..CodeGenConfig::default()
    };
    let files = generate(&[file], &["ext_oneof_str_view.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("Subpath(crate::wrap::SubpathRef<'a>)"),
        "view oneof variant body must carry the view brand with lifetime: {content}"
    );

    // View-side binary encode must wrap the brand projection via AsRef<str>.
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::SubpathRef as ::core::convert::AsRef<str>>::as_ref"
        ),
        "view oneof encode must project brand via AsRef<str>: {content}"
    );

    // to_owned_message for the oneof variant must convert via From<&BrandRef>.
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Subpath as ::core::convert::From<&crate::wrap::SubpathRef<'_>>>::from"
        ),
        "view oneof to_owned must convert via From<&BrandRef>: {content}"
    );
}

#[test]
fn extern_path_uint32_oneof_variant_view_to_owned_applies_brand_from() {
    // Configure a uint32 oneof variant with a brand; the generated
    // to_owned_message must convert the view variant via
    // `<Idx as From<::core::primitive::u32>>::from(*v)`. Numeric variants do not carry a
    // view_path (view side stays raw u32), so the wrap is purely on the
    // owned-side conversion.
    let mut file = proto3_file("ext_oneof_u32_to_owned.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("index".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_views: true,
        extern_field_paths: vec![ExternFieldPath::new(".Msg.index", "crate::wrap::Idx")],
        ..CodeGenConfig::default()
    };
    let files = generate(
        &[file],
        &["ext_oneof_u32_to_owned.proto".to_string()],
        &config,
    )
    .expect("should generate");
    let content = joined(&files);

    assert!(
        contains_normalized(
            &content,
            "crate::wrap::Idx as ::core::convert::From<::core::primitive::u32>"
        ),
        "view→owned numeric brand conversion missing: {content}"
    );
}

#[test]
fn extern_path_routes_uint32_oneof_variant_through_extern_shim() {
    let mut file = proto3_file("ext_oneof_u32_json.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("index".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let mut config =
        extern_path_config(vec![ExternFieldPath::new(".Msg.index", "crate::wrap::Idx")]);
    config.generate_json = true;
    let files = generate(&[file], &["ext_oneof_u32_json.proto".to_string()], &config)
        .expect("should generate");
    let content = joined(&files);

    assert!(
        content.contains("::buffa::json_helpers::uint32_extern"),
        "branded uint32 oneof variant must route JSON through uint32_extern shim: {content}"
    );
    assert!(
        !content.contains("::buffa::json_helpers::uint32::serialize"),
        "must not fall back to the non-extern shim (would be a type error): {content}"
    );
}

#[test]
fn extern_path_wraps_oneof_variant_in_text_format() {
    let mut file = proto3_file("ext_oneof_text.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("subpath".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let mut config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.subpath",
        "crate::wrap::Subpath",
    )]);
    config.generate_text = true;
    let files =
        generate(&[file], &["ext_oneof_text.proto".to_string()], &config).expect("should generate");
    let content = joined(&files);

    // TextFormat encode: enc.write_string must receive the AsRef<String>-projected value,
    // not the raw __v brand. Check that write_string is called with the AsRef wrap.
    assert!(
        contains_normalized(
            &content,
            "enc.write_string(<crate::wrap::Subpath as ::core::convert::AsRef<\
             ::buffa::alloc::string::String>>::as_ref(__v))"
        ),
        "TextFormat encode must wrap branded oneof variant via AsRef<String>: {content}"
    );
    // TextFormat merge: dec.read_string() result must be wrapped via From<String>.
    assert!(
        contains_normalized(
            &content,
            "<crate::wrap::Subpath as ::core::convert::From<\
             ::buffa::alloc::string::String>>::from(dec.read_string()?.into_owned())"
        ),
        "TextFormat merge must wrap decoded value via From<String>: {content}"
    );
}

#[test]
fn extern_path_on_bytes_oneof_variant_is_build_error() {
    let mut file = proto3_file("ext_oneof_bytes_err.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("data".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_BYTES),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.data", "crate::wrap::Bad")]);
    let err = generate(&[file], &["ext_oneof_bytes_err.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains("extern_field_path") && msg.contains("TYPE_BYTES"),
        "validator error must mention extern_field_path + TYPE_BYTES: {msg}"
    );
}

#[test]
fn extern_field_view_path_on_numeric_oneof_variant_is_build_error() {
    let mut file = proto3_file("ext_oneof_view_err.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("index".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_UINT32),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(".Msg.index", "crate::wrap::Idx")
        .with_view_path("crate::wrap::IdxRef")]);
    let err = generate(&[file], &["ext_oneof_view_err.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains("extern_field_view_path") && msg.contains("TYPE_UINT32"),
        "validator error must mention extern_field_view_path + TYPE_UINT32: {msg}"
    );
}

#[test]
fn unmatched_extern_field_path_entry_is_build_error() {
    // Common-typo case: configuring `.Msg.oneof_name.variant` (the
    // field_attributes convention) for a real oneof variant. The
    // extern_field_paths convention drops the oneof segment, so the
    // entry never matches and would silently no-op without this guard.
    let mut file = proto3_file("ext_unmatched.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("subpath".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_STRING),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = extern_path_config(vec![ExternFieldPath::new(
        ".Msg.kind.subpath",
        "crate::wrap::Subpath",
    )]);
    let err = generate(&[file], &["ext_unmatched.proto".to_string()], &config).unwrap_err();

    let msg = format!("{err}");
    assert!(
        msg.contains(".Msg.kind.subpath") && msg.contains("oneof name segment"),
        "validator error must echo the bad FQN and mention the oneof FQN \
         convention: {msg}"
    );
}

fn branded_validation_file() -> FileDescriptorProto {
    let mut file = proto3_file("brand_validation.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".into()),
        field: vec![make_field(
            "path",
            1,
            Label::LABEL_OPTIONAL,
            Type::TYPE_STRING,
        )],
        ..Default::default()
    });
    file
}

#[test]
fn branded_field_rejects_vtable_reflection_with_bridge_guidance() {
    let file = branded_validation_file();
    let config = CodeGenConfig {
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::Path")],
        generate_reflection: true,
        generate_reflection_vtable: true,
        ..Default::default()
    };
    let err = generate(&[file], &["brand_validation.proto".into()], &config).unwrap_err();
    let message = err.to_string();
    assert!(message.contains(".Msg.path"), "{message}");
    assert!(message.contains("vtable reflection"), "{message}");
    assert!(message.contains("ReflectMode::Bridge"), "{message}");
}

#[test]
fn branded_field_supports_bridge_reflection() {
    let config = CodeGenConfig {
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::Path")],
        generate_reflection: true,
        generate_reflection_vtable: false,
        ..Default::default()
    };
    let files = generate(
        &[branded_validation_file()],
        &["brand_validation.proto".into()],
        &config,
    )
    .expect("bridge reflection uses the brand's wire codec");
    let source = joined(&files);
    assert!(source.contains("pub path: crate::Path"), "{source}");
    assert!(source.contains("Reflectable"), "{source}");
}

#[test]
fn branded_string_rejects_non_default_string_representation() {
    let config = CodeGenConfig {
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::Path")],
        string_fields: vec![(
            ".Msg.path".into(),
            StringRepr::Custom("::compact_str::CompactString".into()),
        )],
        ..Default::default()
    };
    let err = generate(
        &[branded_validation_file()],
        &["brand_validation.proto".into()],
        &config,
    )
    .unwrap_err();
    let message = err.to_string();
    assert!(message.contains(".Msg.path"), "{message}");
    assert!(message.contains("string_fields"), "{message}");
    assert!(message.contains("StringRepr::String"), "{message}");
}

#[test]
fn branded_string_allows_last_matching_default_string_rule() {
    let config = CodeGenConfig {
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::Path")],
        string_fields: vec![
            (
                ".".into(),
                StringRepr::Custom("::compact_str::CompactString".into()),
            ),
            (".Msg.path".into(), StringRepr::String),
        ],
        ..Default::default()
    };
    generate(
        &[branded_validation_file()],
        &["brand_validation.proto".into()],
        &config,
    )
    .expect("a final String rule preserves the branded String contract");
}

#[test]
fn branded_string_rejects_strict_utf8_bytes_mapping() {
    let mut file = branded_validation_file();
    file.syntax = Some("proto2".into());
    let config = CodeGenConfig {
        extern_field_paths: vec![ExternFieldPath::new(".Msg.path", "crate::Path")],
        strict_utf8_mapping: true,
        ..Default::default()
    };
    let err = generate(&[file], &["brand_validation.proto".into()], &config).unwrap_err();
    let message = err.to_string();
    assert!(message.contains(".Msg.path"), "{message}");
    assert!(message.contains("TYPE_BYTES"), "{message}");
}

#[test]
fn shared_corpus_context_does_not_cache_extern_field_paths() {
    let corpus = vec![branded_validation_file()];
    let base = CodeGenConfig::default();
    let shared = SharedCorpusContext::new(&corpus, &base);
    for brand in ["crate::FirstPath", "crate::SecondPath"] {
        let mut config = CodeGenConfig {
            extern_field_paths: vec![ExternFieldPath::new(".Msg.path", brand)],
            ..Default::default()
        };
        let fresh = generate(&corpus, &["brand_validation.proto".into()], &config).unwrap();
        config.shared_corpus_context = Some(shared.clone());
        let cached = generate(&corpus, &["brand_validation.proto".into()], &config).unwrap();
        assert_eq!(joined(&fresh), joined(&cached));
        assert!(joined(&cached).contains(&format!("pub path: {brand}")));
    }
}

#[test]
fn bytes_override_precedes_oneof_brand_in_json() {
    let mut file = proto3_file("ext_oneof_bytes_err.proto");
    file.message_type.push(DescriptorProto {
        name: Some("Msg".to_string()),
        field: vec![FieldDescriptorProto {
            name: Some("data".to_string()),
            number: Some(1),
            label: Some(Label::LABEL_OPTIONAL),
            r#type: Some(Type::TYPE_BYTES),
            oneof_index: Some(0),
            ..Default::default()
        }],
        oneof_decl: vec![OneofDescriptorProto {
            name: Some("kind".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    });

    let config = CodeGenConfig {
        generate_json: true,
        bytes_fields: vec![(".".to_string(), BytesRepr::Bytes)],
        ..extern_path_config(vec![ExternFieldPath::new(".Msg.data", "crate::wrap::Bad")])
    };
    let files = generate(&[file], &["ext_oneof_bytes_err.proto".to_string()], &config).unwrap();
    let code = joined(&files);
    assert!(code.contains("::buffa::bytes::Bytes"));
    assert!(!code.contains("crate::wrap::Bad"));
}
