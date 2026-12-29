# Encryption Rules

These rules apply when changing TLS, certificate handling, or cryptographic behavior.

## Approved Implementation

- TLS uses `rustls` with the `ring` crypto provider and built-in `webpki-roots` roots in `crates/connectx/src/net/tls.rs` and `crates/connectx/src/http/client.rs`.
- Do not implement custom cryptography, key exchange, or certificate parsing in the repository.
- Do not add another TLS stack or crypto provider without a recorded dependency decision.

## Prohibited

- Disabling certificate or hostname verification.
- Hardcoding private keys, certificates, or session keys in source or tests (test-only self-signed certificates generated at runtime by `rcgen` are allowed).
- Logging key material, tokens, or plaintext credentials.
- Downgrading TLS versions or ALPN protocols in a way that breaks HTTP/1.1 correctness.

## TLS and Certificates

- ALPN must negotiate `http/1.1` for the HTTP client.
- HTTPS connections are pooled per `(Https, host, port)` and never reused across hosts.
- The HTTPS integration test verifies both a trusted local self-signed certificate and rejection of an untrusted certificate.

## Review

- Confirm verification remains enabled by default, no secrets are committed, and tests cover both acceptance and rejection paths.
