//! Regression: string length headers must match msgpack-c 0.5.9 (the C Yar
//! stack), which never emits str8 (`0xd9`). Responses from the Rust server must
//! be byte-for-byte identical to the C server's.

use yar_rs::Packager;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn fixstr_below_32() {
    // 0 -> 0xa0, 31 -> 0xbf
    let mut pk = Packager::new();
    pk.push_string(b"").unwrap();
    assert_eq!(hex(pk.as_bytes()), "a0");
    let mut pk = Packager::new();
    pk.push_string(&[b'x'; 31]).unwrap();
    assert!(hex(pk.as_bytes()).starts_with("bf"));
}

#[test]
fn str16_from_32_to_65535() {
    for len in [32usize, 33, 255, 256] {
        let data = vec![b'a'; len];
        let mut pk = Packager::new();
        pk.push_string(&data).unwrap();
        let h = hex(pk.as_bytes());
        assert!(
            h.starts_with("da"),
            "len {len} should be str16 (0xda), got {}",
            &h[..2]
        );
        let declared = u16::from_be_bytes([pk.as_bytes()[1], pk.as_bytes()[2]]);
        assert_eq!(declared as usize, len);
    }
    // 65535 is the largest str16
    let mut pk = Packager::new();
    pk.push_string(&vec![b'a'; 65535]).unwrap();
    assert_eq!(hex(&pk.as_bytes()[..3]), "daffff");
}

#[test]
fn str32_from_65536() {
    let mut pk = Packager::new();
    pk.push_string(&vec![b'a'; 65536]).unwrap();
    let h = hex(&pk.as_bytes()[..5]);
    assert_eq!(h, "db00010000");
}

#[test]
fn never_emits_str8_marker() {
    // A str8 marker (0xd9) would appear for 32..=255. Ensure it is absent.
    for len in [32usize, 100, 200, 255] {
        let data = vec![0u8; len];
        let mut pk = Packager::new();
        pk.push_string(&data).unwrap();
        assert_ne!(pk.as_bytes()[0], 0xd9, "len {len} must not use str8");
    }
}
