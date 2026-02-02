use zksync_tee_prover_interface::inputs::{TeeVerifierInput, V1TeeVerifierInput};
use zksync_tee_verifier::Verify;

use riscv_common::csr_read_word;

fn get_input() -> V1TeeVerifierInput {
    let byte_len = csr_read_word();
    println!("Input byte length: {}", byte_len);
    let input_words = byte_len.div_ceil(4);
    let mut input_data = Vec::with_capacity((input_words * 4) as usize);
    for _idx in 0..input_words {
        let word = csr_read_word();
        input_data.extend_from_slice(&word.to_be_bytes());
    }
    input_data.truncate(byte_len as usize);

    let (input, _): (TeeVerifierInput, _) =
        bincode::serde::decode_from_slice(&input_data, bincode::config::standard())
            .expect("Failed to deserialize TeeVerifierInput");
    println!("Decoded");

    match input {
        TeeVerifierInput::V1(data) => data,
        _ => panic!("Unsupported TeeVerifierInput version"),
    }
}

pub fn run() {
    let input = get_input();

    println!("Start verify");
    let result = input.verify();
    println!("Done");
    // assert!(result.is_ok());
    // assert!(result.is_err());
    if let Err(err) = result {
        let err_str = format!("Verification failed: {:?}", err);
        for chunk in err_str.as_bytes().chunks(64) {
            let chunk_str = core::str::from_utf8(chunk).unwrap();
            println!("{}", chunk_str);
        }
        panic!("Verification failed");
    }
}
