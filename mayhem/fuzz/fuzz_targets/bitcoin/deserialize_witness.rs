// SPDX-License-Identifier: CC0-1.0
// Additive Mayhem harness — generated from ../../../fuzz/fuzz_targets/bitcoin/deserialize_witness.rs (libfuzzer-sys port).
#![no_main]

use bitcoin::consensus::{deserialize, serialize};
use bitcoin::witness::Witness;

fn do_test(data: &[u8]) {
    let w: Result<Witness, _> = deserialize(data);
    if let Ok(witness) = w {
        let serialized = serialize(&witness);
        assert_eq!(data, &serialized[..]);
    }
}

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    do_test(data);
});
