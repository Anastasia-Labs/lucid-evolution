use cml_chain::transaction::NativeScript;
use cml_core::serialization::{Deserialize, Serialize};

const DEPTH: usize = 10_000;

fn read(hex: &str) -> Result<NativeScript, String> {
    NativeScript::from_cbor_bytes(&hex::decode(hex).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn deep_scripts_survive_every_operation() {
    let key = "8200581c".to_owned() + &"07".repeat(28);
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || {
            for (prefix, suffix) in [
                ("820181", ""),
                ("820281", ""),
                ("83030181", ""),
                ("82180181", ""),
                ("9f03209f", "ffff"),
            ] {
                let raw = prefix.repeat(DEPTH) + &key + &suffix.repeat(DEPTH);
                let script = read(&raw).unwrap();
                let copy = script.clone();
                drop(script);
                assert_eq!(hex::encode(copy.to_cbor_bytes()), raw);
                let canonical = read(&hex::encode(copy.to_canonical_cbor_bytes())).unwrap();
                let signers = canonical.get_required_signers();
                assert_eq!(signers.len(), 1);
                assert!(canonical.verify(None, None, &signers));
                assert!(read(&prefix.repeat(DEPTH)).is_err());
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_required_count_is_a_signed_64_bit_integer() {
    for (hex, n) in [
        ("20", -1),
        ("3800", -1),
        ("3b7fffffffffffffff", i64::MIN),
        ("1b7fffffffffffffff", i64::MAX),
    ] {
        let raw = format!("8303{hex}80");
        let script = read(&raw).unwrap();
        assert_eq!(hex::encode(script.to_cbor_bytes()), raw);
        assert_eq!(script, NativeScript::new_script_n_of_k(n, vec![]));
        assert_eq!(script.verify(None, None, &vec![]), n <= 0);
    }
    assert!(read("83033b800000000000000080").is_err());
    assert!(read("83031b800000000000000080").is_err());
}

#[test]
fn malformed_lists_are_refused() {
    for raw in [
        "820182820180ff",
        "82019f",
        "9f0180",
        "9f018000",
        "830180",
        "820680",
    ] {
        assert!(read(raw).is_err(), "{}", raw);
    }
}
