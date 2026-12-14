use assert_cmd::Command;

#[test]
fn exits_non_zero_for_missing_command() {
    Command::cargo_bin("cli-which")
        .unwrap()
        .arg("definitely_not_a_real_binary_xyz")
        .assert()
        .failure();
}
