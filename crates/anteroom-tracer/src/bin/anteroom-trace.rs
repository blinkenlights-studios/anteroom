#![forbid(unsafe_code)]
use anteroom_core::{Error, Result};
use anteroom_tracer::demo;
fn main() -> Result<()> {
    let core = std::env::current_exe()?.with_file_name("anteroom-core");
    let scenario = std::env::args().nth(1).unwrap_or_default();
    let outcome = match scenario.as_str() {
        "pair" => demo::pair(&core),
        "offline" => demo::offline(&core),
        "recover" => demo::recover(&core),
        "brief" => demo::brief(&core),
        _ => Err(Error("expected pair, offline, recover or brief")),
    }?;
    println!("{scenario} {outcome}");
    Ok(())
}
