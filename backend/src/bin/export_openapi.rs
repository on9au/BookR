use bookr_backend::presentation::routes::docs::openapi;

fn main() {
    // Write the OpenAPI documentation to a file.
    let json = serde_json::to_string_pretty(&openapi()).unwrap();
    std::fs::write("openapi.json", json).unwrap();
}
