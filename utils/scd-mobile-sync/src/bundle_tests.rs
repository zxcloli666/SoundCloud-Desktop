use ed25519_dalek::SigningKey;

use super::*;

fn sample_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn sample_bundle(key: &SigningKey) -> Bundle {
    let mut b = Bundle {
        contract: CONTRACT,
        serial: SERIAL_FLOOR + 1,
        not_after: 2_000_000_000,
        kid: "k1".to_owned(),
        min_app_version: Some("9.1.0".to_owned()),
        allowed_hosts: vec!["api-mobile.soundcloud.com".to_owned()],
        page_hosts: vec![
            "api-mobile.soundcloud.com".to_owned(),
            "captcha-delivery.com".to_owned(),
        ],
        script: "function describe(ctx) return { should_prompt = false } end".to_owned(),
        sig: String::new(),
    };
    b.sign(key);
    b
}

#[test]
fn valid_bundle_passes() {
    let key = sample_key();
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = sample_bundle(&key);
    assert_eq!(check(&bundle, &keys, "9.1.0", 1_900_000_000, 0), Ok(()));
}

#[test]
fn rejects_tampered_script() {
    let key = sample_key();
    let keys = Keys::from_pair("k1", key.verifying_key());
    let mut bundle = sample_bundle(&key);
    bundle.script.push(' ');
    assert_eq!(
        check(&bundle, &keys, "9.1.0", 1_900_000_000, 0),
        Err(Reject::BadSignature)
    );
}

#[test]
fn rejects_wrong_contract_and_old_serial_and_expiry() {
    let key = sample_key();
    let keys = Keys::from_pair("k1", key.verifying_key());

    let mut wrong_contract = sample_bundle(&key);
    wrong_contract.contract = CONTRACT + 1;
    wrong_contract.sign(&key);
    assert_eq!(
        check(&wrong_contract, &keys, "9.1.0", 1_900_000_000, 0),
        Err(Reject::Contract)
    );

    let bundle = sample_bundle(&key);
    assert_eq!(
        check(&bundle, &keys, "9.1.0", 2_000_000_000, 0),
        Err(Reject::Expired)
    );
    assert_eq!(
        check(&bundle, &keys, "9.1.0", 1_900_000_000, bundle.serial + 1),
        Err(Reject::OldSerial)
    );
}

#[test]
fn enforces_min_app_version() {
    let key = sample_key();
    let keys = Keys::from_pair("k1", key.verifying_key());
    let bundle = sample_bundle(&key);
    assert_eq!(
        check(&bundle, &keys, "9.0.9", 1_900_000_000, 0),
        Err(Reject::MinAppVersion)
    );
    assert_eq!(check(&bundle, &keys, "9.1.0", 1_900_000_000, 0), Ok(()));
    assert_eq!(
        check(&bundle, &keys, "9.2.0-beta.1", 1_900_000_000, 0),
        Ok(())
    );
}

#[test]
fn rejects_local_or_ip_hosts_in_signed_bundle() {
    let key = sample_key();
    let keys = Keys::from_pair("k1", key.verifying_key());
    let mut bundle = sample_bundle(&key);
    bundle.allowed_hosts = vec!["127.0.0.1".to_owned()];
    bundle.sign(&key);
    assert_eq!(
        check(&bundle, &keys, "9.1.0", 1_900_000_000, 0),
        Err(Reject::BadHosts)
    );

    bundle.allowed_hosts = vec!["api.internal".to_owned()];
    bundle.sign(&key);
    assert_eq!(
        check(&bundle, &keys, "9.1.0", 1_900_000_000, 0),
        Err(Reject::BadHosts)
    );
}
