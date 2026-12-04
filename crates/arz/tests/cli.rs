//! Command tests for the `arz` binary: what a person sees with no command yet.

// The tests sit in a `mod tests` so that `clippy::tests_outside_test_module` holds for this file
// as for every other one.
#[cfg(test)]
mod tests {
    use assert_cmd::{Command, cargo::cargo_bin_cmd};

    #[test]
    fn version_names_the_binary_and_exits_zero() {
        let mut command: Command = cargo_bin_cmd!("arz");
        command
            .arg("--version")
            .assert()
            .success()
            .stdout(format!("arz {}\n", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn no_arguments_prints_help_and_exits_with_a_usage_error() {
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command.output().expect("arz runs");
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: arz"));
    }
}
