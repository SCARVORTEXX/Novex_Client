use base64::{engine::general_purpose::STANDARD, Engine as _};
use cargo_packager::sign::decode_private_key;
use minisign::PublicKey;
use std::{env, fs::OpenOptions, io::Write, process};

fn main() {
    if let Err(error) = run() {
        eprintln!("::error::Could not validate NOVEX updater signing keys: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let private_key = env::var("CARGO_PACKAGER_SIGN_PRIVATE_KEY")
        .map_err(|_| "CARGO_PACKAGER_SIGN_PRIVATE_KEY is missing")?;
    let password = env::var("CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD").unwrap_or_default();
    let configured_public_key = env::var("NOVEX_UPDATER_PUBKEY").unwrap_or_default();

    // Derive the public key from the same private key used by cargo-packager.
    // The private key and password are never printed or written to workflow outputs.
    let secret_key = decode_private_key(&private_key, Some(&password))?;
    let public_key = PublicKey::from_secret_key(&secret_key)?;
    let public_key_box = public_key.to_box()?.to_string();
    let derived_public_key = STANDARD.encode(public_key_box);

    println!("Derived NOVEX_UPDATER_PUBKEY (safe to publish):");
    println!("{derived_public_key}");

    // Release builds consume this output directly, so a separately maintained
    // repository variable cannot silently drift out of sync with the signing secret.
    if let Ok(output_path) = env::var("GITHUB_OUTPUT") {
        let mut output = OpenOptions::new().create(true).append(true).open(output_path)?;
        writeln!(output, "public_key={derived_public_key}")?;
    }

    // Empty means derive-only (first-time setup / release pipeline). If a public
    // key was explicitly configured, still verify that it matches the private key.
    if configured_public_key.trim().is_empty() {
        println!("Public key derived successfully.");
        return Ok(());
    }

    if configured_public_key.trim() != derived_public_key {
        return Err(concat!(
            "NOVEX_UPDATER_PUBKEY does not match CARGO_PACKAGER_SIGN_PRIVATE_KEY. ",
            "Update the repository Actions variable or remove it to derive the key ",
            "directly during release builds. The private key was not printed."
        ).into());
    }

    println!("NOVEX updater public/private signing key pair matches.");
    Ok(())
}
