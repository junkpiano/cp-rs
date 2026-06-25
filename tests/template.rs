use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn binary_exits_without_waiting_for_eof_when_no_input_is_needed() {
    let exe = env!("CARGO_BIN_EXE_cp-rs");
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn binary");

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(status) = child.try_wait().expect("failed to poll child process") {
            assert!(status.success(), "binary exited unsuccessfully: {status}");
            return;
        }

        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("binary kept waiting for stdin even though the template requested no input");
        }

        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn ac_library_dsu_is_available_in_the_template() {
    let mut dsu = ac_library::Dsu::new(3);
    dsu.merge(0, 1);

    assert!(dsu.same(0, 1));
    assert!(!dsu.same(0, 2));
}
