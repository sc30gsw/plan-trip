#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

#[test]
fn committed_openapi_yml_matches_the_routes() {
    let out = Command::new(env!("CARGO_BIN_EXE_openapi"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let committed =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../openapi.yml")).unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), committed);
}
