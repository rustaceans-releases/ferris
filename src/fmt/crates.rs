use exec::exec;
use crate::get::exec;

pub fn get_cargo_crates() -> usize {
    exec("cargo install --list")
        .map(|out| out.lines().filter(|l| !l.starts_with(' ')).count())
        .unwrap_or(0)
}
