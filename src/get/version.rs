use exec::exec;
use crate::get::exec;

pub fn get_version(cmd: &str) -> String {
    exec(cmd)
        .and_then(|out| out.split_whitespace().nth(1).map(String::from))
        .unwrap_or_else(|| "not present".into())
}