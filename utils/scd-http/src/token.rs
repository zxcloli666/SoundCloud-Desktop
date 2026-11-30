use subtle::ConstantTimeEq;

pub fn random_hex() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the os has no random source");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn same(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}
