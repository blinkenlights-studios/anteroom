#![forbid(unsafe_code)]
fn main() -> anteroom_core::Result<()> {
    let a: Vec<_> = std::env::args().collect();
    anteroom_core::require(
        a.len() == 6 && a[1] == "serve" && a[2] == "--dir" && a[4] == "--owner",
        "expected serve --dir <scratch> --owner <id>",
    )?;
    anteroom_tracer::serve(std::path::Path::new(&a[3]), &a[5])
}
