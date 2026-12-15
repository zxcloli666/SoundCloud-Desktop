use std::env;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::SigningKey;
use scd_mobile_sync::{Bundle, CONTRACT, Keys, SERIAL_FLOOR, check};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|item| item.trim().to_ascii_lowercase())
        .filter(|item| !item.is_empty())
        .collect()
}

fn random_seed() -> Result<[u8; 32], String> {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut seed = [0u8; 32];
        let mut file =
            fs::File::open("/dev/urandom").map_err(|e| format!("open /dev/urandom: {e}"))?;
        file.read_exact(&mut seed)
            .map_err(|e| format!("read /dev/urandom: {e}"))?;
        Ok(seed)
    }
    #[cfg(not(unix))]
    {
        Err("keygen requires unix /dev/urandom; pass a 32-byte base64 key to `sign`".to_owned())
    }
}

fn run_keygen(args: &[String]) -> Result<(), String> {
    let kid = arg(args, "--kid").unwrap_or_else(|| "k1".to_owned());
    let seed = random_seed()?;
    let signing = SigningKey::from_bytes(&seed);
    let verify = signing.verifying_key();
    let priv_b64 = STANDARD.encode(seed);
    let pub_b64 = STANDARD.encode(verify.to_bytes());
    println!("SIGNING_KEY_B64={priv_b64}");
    println!("MOBILE_SYNC_BUNDLE_KEYS={kid}:{pub_b64}");
    Ok(())
}

fn run_sign(args: &[String]) -> Result<(), String> {
    let key_b64 = arg(args, "--key")
        .or_else(|| env::var("MOBILE_SYNC_SIGNING_KEY").ok())
        .ok_or("missing --key or MOBILE_SYNC_SIGNING_KEY")?;
    let seed_bytes: [u8; 32] = STANDARD
        .decode(key_b64.trim())
        .map_err(|e| format!("invalid base64 key: {e}"))?
        .try_into()
        .map_err(|_| "signing key must decode to 32 bytes")?;
    let signing = SigningKey::from_bytes(&seed_bytes);

    let kid = arg(args, "--kid").unwrap_or_else(|| "k1".to_owned());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let serial: i64 = arg(args, "--serial")
        .map(|s| {
            s.parse::<i64>()
                .map_err(|e| format!("invalid --serial: {e}"))
        })
        .transpose()?
        .unwrap_or_else(|| SERIAL_FLOOR.max(now) + 1);
    let ttl_days: i64 = arg(args, "--ttl-days")
        .map(|s| {
            s.parse::<i64>()
                .map_err(|e| format!("invalid --ttl-days: {e}"))
        })
        .transpose()?
        .unwrap_or(90);
    let not_after = now + ttl_days.max(1) * 86_400;
    let min_app_version = arg(args, "--min-app-version");
    let allowed_hosts = split_csv(
        &arg(args, "--allowed-hosts").ok_or("missing --allowed-hosts (comma-separated domains)")?,
    );
    let page_hosts = split_csv(
        &arg(args, "--page-hosts").ok_or("missing --page-hosts (comma-separated domains)")?,
    );
    let script_path = arg(args, "--script").ok_or("missing --script <path.lua>")?;
    let script =
        fs::read_to_string(&script_path).map_err(|e| format!("read {script_path}: {e}"))?;

    let mut bundle = Bundle {
        contract: CONTRACT,
        serial,
        not_after,
        kid: kid.clone(),
        min_app_version,
        allowed_hosts,
        page_hosts,
        script,
        sig: String::new(),
    };
    bundle.sign(&signing);

    let keys = Keys::from_pair(kid, signing.verifying_key());
    let check_version = bundle.min_app_version.as_deref().unwrap_or("9.9.9");
    check(&bundle, &keys, check_version, now, 0)
        .map_err(|reject| format!("self-check failed: {}", reject.code()))?;

    let json = serde_json::to_string_pretty(&bundle).map_err(|e| format!("serialize: {e}"))?;
    if let Some(out) = arg(args, "--out") {
        fs::write(&out, format!("{json}\n")).map_err(|e| format!("write {out}: {e}"))?;
        eprintln!("wrote signed bundle (serial={serial}, not_after={not_after}) to {out}");
    } else {
        println!("{json}");
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let res = match args.first().map(String::as_str) {
        Some("keygen") => run_keygen(&args[1..]),
        Some("sign") => run_sign(&args[1..]),
        _ => Err(
            "usage:\n  sign_bundle keygen [--kid k1]\n  sign_bundle sign --key <b64> --kid <kid> --allowed-hosts <csv> --page-hosts <csv> --script <file.lua> [--serial N] [--ttl-days 90] [--min-app-version 9.1.0] [--out bundle.json]"
                .to_owned(),
        ),
    };
    if let Err(error) = res {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
