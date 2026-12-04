fn main() -> Result<(), Box<dyn std::error::Error>> {
    buffa_build::Config::new()
        .files(&[
            "../proto/example.proto",
            "../proto/defaults.proto",
            "../proto/floats.proto",
        ])
        .includes(&["../proto"])
        .extern_field_path(".floats.Values.f", "crate::Scalar<f32>")
        .extern_field_path(".floats.Values.d", "crate::Scalar<f64>")
        .generate_views(true)
        .generate_json(true)
        .generate_text(true)
        .lazy_views(true)
        .extern_field_path(".defaults.Required.path", "::extern_brand::Foo")
        .extern_field_path(".defaults.Required.idx", "::extern_brand::Idx")
        .extern_field_path_with_view(
            ".example.Msg.path",
            "::extern_brand::Foo",
            "::extern_brand::FooRef",
        )
        .extern_field_path(".example.Msg.idx", "::extern_brand::Idx")
        .extern_field_path_with_view(
            ".example.Msg.opt_path",
            "::extern_brand::Foo",
            "::extern_brand::FooRef",
        )
        .extern_field_path(".example.Msg.opt_idx", "::extern_brand::Idx")
        .compile()?;
    Ok(())
}
