//! A small made-up package, for dod's gate to judge.

pub fn double(n: u32) -> u64 {
    u64::from(n) * 2
}

/// A greeting that says which system it comes from.
#[cfg(target_os = "linux")]
pub fn greet(name: &str) -> String {
    let mut text = String::from("Hello, ");
    text.push_str(name);
    text.push_str(", from ");
    text.push_str("Linux");
    text
}

/// A greeting that says which system it comes from.
#[cfg(target_os = "macos")]
pub fn greet(name: &str) -> String {
    let mut text = String::from("Hello, ");
    text.push_str(name);
    text.push_str(", from ");
    text.push_str("macOS");
    text
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_two() {
        assert_eq!(super::double(2), 4);
    }

    #[test]
    fn greets_from_its_own_system() {
        let greeting = super::greet("Ada");
        assert!(["Hello, Ada, from Linux", "Hello, Ada, from macOS"].contains(&greeting.as_str()));
    }
}
