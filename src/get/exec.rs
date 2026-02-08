use std::process::Command;

pub fn exec(cmd: &str) -> Option<String> {
    let mut parts = cmd.split_whitespace();
    let program = parts.next()?;
    let output = Command::new(program).args(parts).output().ok()?;
    String::from_utf8(output.stdout).ok()
}
