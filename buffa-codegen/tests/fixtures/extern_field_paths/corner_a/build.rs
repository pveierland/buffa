fn main() -> Result<(), Box<dyn std::error::Error>> {
    buffa_build::Config::new()
        .files(&["../proto/example.proto", "proto/repeated.proto"])
        .includes(&["../proto", "proto"])
        .generate_views(false)
        .generate_json(false)
        .generate_text(true)
        .extern_field_path(".example.Msg.path", "::extern_brand::Foo")
        .extern_field_path(".example.Msg.idx", "::extern_brand::Idx")
        .extern_field_path(".example.Msg.opt_path", "::extern_brand::Foo")
        .extern_field_path(".example.Msg.opt_idx", "::extern_brand::Idx")
        .extern_field_path(".repeated.Items.packed_indices", "crate::Number")
        .extern_field_path(".repeated.Items.unpacked_indices", "crate::Number")
        .extern_field_path(".repeated.Items.fixed_indices", "crate::Number")
        .extern_field_path(".repeated.Items.paths", "::extern_brand::Foo")
        .compile()?;
    Ok(())
}
