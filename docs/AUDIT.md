# Dependency audit

CI runs `cargo audit --deny warnings`, and so can you locally — acknowledged
advisories live in `.cargo/audit.toml`, so the command reproduces the CI result
without extra flags. Exceptions must name the transitive owner, state why the
code is not directly replaceable here, and carry a review date.

| Advisory | Dependency path | Decision | Review by |
|---|---|---|---|
| `RUSTSEC-2026-0173` | `age` → `i18n-embed-fl` → `proc-macro-error2` | Unmaintained build-time procedural macro; no reported vulnerability. `age` owns the dependency. Recheck for an `age` release that removes it. | 2026-10-12 |
| `RUSTSEC-2026-0387` | `age` → `age-core` → `hpke` → `p256` → `elliptic-curve` → `crypto-bigint` 0.5 | Timing side channels in constant-time arithmetic. Reached only through P-256 tag recipients; notema creates and decrypts with X25519 and scrypt only. `age` 0.12.1 is the latest release. Recheck for an `age` release on `crypto-bigint` ≥ 0.7.6. | 2027-02-08 |
| `RUSTSEC-2026-0374` | `age` → `i18n-embed-fl` → `i18n-embed` → `i18n-config` → `basic-toml` | Unmaintained build-time TOML parser for age's localization; no reported vulnerability. `age` owns the dependency. | 2027-02-08 |
| `RUSTSEC-2026-0370`, `RUSTSEC-2026-0371`, `RUSTSEC-2026-0372` | `zbus` 5 → `zvariant`, `zbus_names`, `zvariant_derive` (via `keyring`'s Secret Service store and `notema-context`'s GeoClue client) | Merged into `zbus` 6; no reported vulnerability. Clears when `keyring`'s store moves to `zbus` 6 and `notema-context` follows. | 2027-02-08 |
