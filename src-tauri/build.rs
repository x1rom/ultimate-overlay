fn main() {
    tauri_build::build();
    cynic_codegen::register_schema("startgg")
        .from_sdl_file("graphql/schema.graphql")
        .unwrap()
        .as_default()
        .unwrap();
}
