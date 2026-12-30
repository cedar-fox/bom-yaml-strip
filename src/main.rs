use std::{env, fs};
fn main() {
    let cfg = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let target = cfg.lines().find_map(|l| l.strip_prefix("path = ")).unwrap().trim_matches('"');
    let bytes = fs::read(target).unwrap();
    let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]);
    if let Some(clean) = stripped {
        fs::write(target, clean).unwrap();
    }
    println!("{{\"path\":\"{}\",\"stripped\":{}}}", target, stripped.is_some());
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
