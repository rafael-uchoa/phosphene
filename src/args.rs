//! What was written behind the name of the program.

pub fn flag(name: &str) -> bool {
    std::env::args().skip(1).any(|a| a == name)
}
/// The word after `name`.
pub fn arg(name: &str) -> Option<String> {
    let mut a = std::env::args().skip(1);
    a.find(|x| x == name)?;
    a.next()
}
pub fn num(name: &str, or: f32) -> f32 {
    arg(name).and_then(|s| s.parse().ok()).unwrap_or(or)
}
