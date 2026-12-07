// The parity test (tests/parity/parity.mjs): the JS server and this one side by side, the same requests, the same
// answers. It needs Node (and npm, to install the JS server's `ws`), so it only runs when asked:
//
//   cargo test -p goofy-server --test parity -- --ignored
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "needs Node and npm: cargo test -p goofy-server --test parity -- --ignored"]
fn same_answers_as_the_js_server() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("parity").join("parity.mjs");
    let status = Command::new("node").arg(script).arg(env!("CARGO_BIN_EXE_goofy-server")).status().expect("node");
    assert!(status.success(), "the JS and Rust servers answered differently (see above)");
}
