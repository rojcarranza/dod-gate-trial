//! A small made-up package, for dod's gate to judge.

pub fn double(n: u32) -> u64 {
    u64::from(n) + 2
}

pub fn triple(n: u32) -> u64 {
    u64::from(n) * 3
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_two() {
        assert_eq!(super::double(3), 6);
    }

    #[test]
    fn triples_two() {
        assert_eq!(super::triple(2), 6);
    }
}
