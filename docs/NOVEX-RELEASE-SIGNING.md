# NOVEX automatic update signing

NOVEX automatic updates use cargo-packager signatures. The public key is embedded in release builds; the matching private key is used only by GitHub Actions to sign each Windows installer. Never commit or share the private key.

## One-time repository configuration

1. Generate a cargo-packager signing key pair with the pinned cargo-packager version used by CI (`0.11.8`).
2. Save the private key and its password (if one was set) securely. Never paste either into chat, an issue, a commit, or a workflow file.
3. Add the private key as the repository Actions secret `CARGO_PACKAGER_SIGN_PRIVATE_KEY`.
4. If the key is password-protected, add its password as the repository Actions secret `CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD`. For an unencrypted key, leave this secret unset.

The release workflow derives the public key directly from `CARGO_PACKAGER_SIGN_PRIVATE_KEY` during the release build. A separate `NOVEX_UPDATER_PUBKEY` repository variable is not required. The derived public key is passed to both the launcher build and installer packaging, so the embedded verification key and installer signature are generated from the same key pair.

The release workflow validates the updater manifest and signature before publishing the release assets. The first key-enabled release must be downloaded and installed manually by users whose installed build has no updater public key. Later signed releases can be detected and installed by the in-app updater.

## Key safety

- Keep this key pair stable across releases. Replacing it without a planned key rotation prevents already-installed clients from verifying future updates.
- The private key and password must remain GitHub Actions secrets. The derived public key is safe to publish.
- Nightly builds remain unsigned and do not auto-update.
- Windows Authenticode / SmartScreen publisher signing is separate from the updater signature and is not configured by the updater key.

## Verify the configured key pair on GitHub

The repository includes a **Verify NOVEX Updater Signing Keys** workflow. Run it from the Actions tab using the branch that contains this workflow. It derives the public key from the stored private-key secret using cargo-packager 0.11.8. The workflow never prints the private key or password.

If the private-key secret is missing or invalid, verification fails. If an optional `NOVEX_UPDATER_PUBKEY` repository variable is configured, the workflow checks that it matches the derived public key. Remove or correct a stale variable if the check reports a mismatch; do not regenerate the private key just to fix a variable mismatch.
