#![no_main]
use fss::{output::{render_csv, render_json, escape_name}, Node};
use libfuzzer_sys::fuzz_target;
use std::{ffi::OsStr, io::sink, path::PathBuf};

fuzz_target!(|input: &[u8]| {
    let path = PathBuf::from(String::from_utf8_lossy(input).into_owned());
    let node = Node::file(path.clone(), input.len() as u64, input.len() as u64);
    let mut output = sink();
    let _ = render_json(&node, &mut output);
    let _ = render_csv(&node, &mut output);
    let _ = escape_name(OsStr::new(&path), true);
    let _ = serde_json::to_string(&node);
});
