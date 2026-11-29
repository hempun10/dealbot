// The dashboard (apps/web/dist) is embedded with include_dir. An empty folder keeps `cargo test` working without a
// web build; the binary then answers /dashboard with 503. Rebuild when the web build changes.
fn main() {
    std::fs::create_dir_all("../web/dist").expect("create apps/web/dist");
    println!("cargo:rerun-if-changed=../web/dist");
}
