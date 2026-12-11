#![forbid(unsafe_code)]
fn main() -> anteroom_core::Result<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() >= 5 && a[1] == "screens" && a[2] == "--dir" {
        return anteroom_tracer::screens::run(std::path::Path::new(&a[3]), &a[4..]);
    }
    anteroom_core::require(
        a.len() == 6 && a[1] == "serve" && a[2] == "--dir" && a[4] == "--owner",
        "expected serve --dir <scratch> --owner <id>",
    )?;
    anteroom_tracer::serve(std::path::Path::new(&a[3]), &a[5])
}
