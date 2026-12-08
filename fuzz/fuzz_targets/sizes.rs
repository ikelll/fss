#![no_main]
use fss::Node;
use libfuzzer_sys::fuzz_target;
use std::path::PathBuf;

fuzz_target!(|input: &[u8]| {
    let value = u64::from_le_bytes(input.get(..8).unwrap_or(&[0; 8]).try_into().unwrap_or([0; 8]));
    let _ = Node::human_size(value, false);
    let _ = Node::human_size(value, true);
    let mut root = Node::empty(PathBuf::from("root"));
    root.add(Node::file(PathBuf::from("file"), value, value));
    let _ = root.size(value & 1 == 1);
});
