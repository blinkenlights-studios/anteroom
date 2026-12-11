use anteroom_tracer::*;
use std::path::Path;

#[test]
fn two_processes_one_authority() {
    let outcome = demo::pair(Path::new(env!("CARGO_BIN_EXE_anteroom-core"))).unwrap();
    assert_eq!(outcome["calls"].n(), 1);
}
#[test]
fn reject_unbounded_or_partial_frames() {
    for bad in [
        &[0xff, 0xff, 0xff, 0xff][..],
        &[0, 0, 0, 2, b'{'],
        &[0, 0, 0, 1, 0xff],
        &[0, 0, 0, 0],
    ] {
        assert!(read_frame(bad).is_err());
    }
}
