extern crate reed_solomon;

use reed_solomon::Encoder;
use reed_solomon::Decoder;

const ECC_LEN: usize = 8;

#[test]
fn helloworld() {
    let data = b"Hello, World!";

    // Create encoder and decoder
    let enc = Encoder::new(ECC_LEN);
    let dec = Decoder::new(ECC_LEN);

    // Encode data
    let encoded = enc.encode(&data[..]);

    // Simulate some transmission errors
    let mut corrupted = *encoded;
    for i in 0..4 {
        corrupted[i] = 0x0;
    }

    // Try to recover data
    let recovered = dec.correct(&mut corrupted, None).unwrap();

    assert_eq!(data, recovered.data());
}

#[test]
fn with_erasures() {
    let data = b"Hello, World!";

    // Create encoder and decoder
    let enc = Encoder::new(ECC_LEN);
    let dec = Decoder::new(ECC_LEN);

    // Encode data
    let encoded = enc.encode(&data[..]);

    // Simulate some transmission errors
    let mut corrupted = *encoded;
    for i in 0..4 {
        corrupted[i] = 0x0;
    }

    // Try to recover data
    let known_erasures = [0, 1, 2];
    let recovered = dec.correct(&mut corrupted, Some(&known_erasures)).unwrap();

    assert_eq!(data, recovered.data());
}

#[test]
#[should_panic(expected = "ecc_len must be at most 255")] fn decoder_rejects_usize_max_ecc_len() {
    Decoder::new(usize::MAX);
}

#[test]
#[should_panic(expected = "ecc_len must be at most 255")] fn decoder_rejects_ecc_len_above_255() {
    Decoder::new(256);
}

#[test]
#[should_panic(expected = "ecc_len must be at most 255")] fn encoder_rejects_ecc_len_above_255() {
    Encoder::new(256);
}

#[test]
fn max_ecc_len_still_works() {
    let _enc = Encoder::new(255);
    let _dec = Decoder::new(255);

    let enc = Encoder::new(254);
    let dec = Decoder::new(254);
    let data = [42u8];
    let encoded = enc.encode(&data[..]);
    let mut corrupted = *encoded;
    corrupted[0] = 0;
    let recovered = dec.correct(&mut corrupted, None).unwrap();
    assert_eq!(data, recovered.data());
}
