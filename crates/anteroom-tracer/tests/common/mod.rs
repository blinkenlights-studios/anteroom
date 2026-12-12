use anteroom_core::{V, parse};
use anteroom_tracer::{Scratch, read_frame, write_frame};
use std::{
    os::unix::net::UnixStream,
    process::{Child, Command},
    thread,
    time::Duration,
};

pub struct Server(pub Scratch, Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.1.kill();
        let _ = self.1.wait();
    }
}
impl Server {
    pub fn start(d: Scratch, args: &[&str]) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_anteroom-core"))
            .args(["screens", "--dir"])
            .arg(&d.0)
            .args(args)
            .spawn()
            .unwrap();
        let mut s = Self(d, child);
        for _ in 0..500 {
            if s.0.0.join("decision.sock").exists()
                && Command::new(env!("CARGO_BIN_EXE_anteroom"))
                    .arg("--dir")
                    .arg(&s.0.0)
                    .arg("ready")
                    .arg(s.1.id().to_string())
                    .output()
                    .unwrap()
                    .status
                    .success()
            {
                return s;
            }
            assert!(s.1.try_wait().unwrap().is_none());
            thread::sleep(Duration::from_millis(10));
        }
        panic!("no socket")
    }
    pub fn cli(&self, args: &[&str], pass: bool) -> V {
        let out = Command::new(env!("CARGO_BIN_EXE_anteroom"))
            .arg("--dir")
            .arg(&self.0.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), pass, "{out:?}");
        parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
    }
    pub fn rpc(&self, socket: &str, v: V) -> V {
        let link = UnixStream::connect(self.0.0.join(socket)).unwrap();
        write_frame(&link, &v).unwrap();
        read_frame(link).unwrap()
    }
}
