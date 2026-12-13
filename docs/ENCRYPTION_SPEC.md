# ENCRYPTION SPEC

Status: F1 design. Not yet implemented; marked [HIPOTESIS] where a value is a
proposal rather than a measurement. This project uses **its own format** and
does not read or write TDENC2.

## 1. Scope

Protects file contents and the index (names, folder paths, sizes, timestamps)
at rest on the device, and the file bytes stored in Telegram when encryption
is on. The Telegram account itself is not end-to-end encrypted; an attacker
with the account sees file count, sizes and timestamps.

## 2. Primitives

| Use | Primitive | Rationale |
| --- | --- | --- |
| Content encryption | XChaCha20-Poly1305 | 24-byte nonce tolerates random nonces; no nonce-reuse hazard |
| Chunk authentication | same AEAD, one record per chunk | seekable, resumable, no whole-file MAC |
| Master key wrap | XChaCha20-Poly1305 with Android Keystore key | hardware-backed where available |
| Passphrase → key | Argon2id | memory-hard; resists GPU cracking |
| Key derivation from master | HKDF-SHA256 | domain separation per purpose |
| Per-part salt | 16 random bytes | never derived from the file |

No `unsafe` code; `#![forbid(unsafe_code)]` in the core crate.

## 3. Key hierarchy

```
Android Keystore (AES-256-GCM or EC P-256 + wrap)   <- never leaves TEE
        │ wraps
        ▼
master_key (32 bytes, random, generated on first run)
        │ HKDF-SHA256(domain="tgcloud:index-v1")      → index_key (32 B)
        │ HKDF-SHA256(domain="tgcloud:content-v1")    → content_key (32 B)
        ▼
per-file: file_key (32 B random) wrapped with content_key
          → stored in the index row, not in Telegram
```

- `index_key` encrypts the local index database's sensitive columns (or the
  whole DB via SQLCipher; decision in F2).
- `content_key` wraps per-file keys; file keys never appear unwrapped outside
  the crypto module.
- Keystore absence (older devices, some emulators) falls back to a key file
  with `0600` permissions, documented in `docs/LIMITATIONS.md`.

## 4. Envelope format

```
offset  size  field
0       6     magic  "TGCLD1"
6       2     format version (u16 LE) = 1
8       16    file uuid (random, also used as AAD context)
24      2     cipher suite (u16 LE) = 1 (XChaCha20-Poly1305)
26      4     chunk size (u32 LE), default 8 MiB
30      8     plaintext length (u64 LE)
38      16    nonce prefix (random)
54      32    header MAC (HMAC-SHA256 over bytes 0..53, key = HKDF(master,"header-mac"))
86      ...   encrypted index metadata (see §5)
```

- The header MAC binds the header; a modified header fails before any chunk.
- AAD for each record: `domain || format_version || file_uuid || chunk_index`
  where `domain = "tgcloud:chunk-v1"`.

## 5. Record layout

Each chunk is one AEAD record, no cross-chunk state:

```
nonce(24) = nonce_prefix(16) || chunk_index_le(8)
record    = XChaCha20-Poly1305(content_key, nonce, aad, plaintext_chunk)
```

- Chunk size default 8 MiB [HIPOTESIS: balances seek latency vs per-record
  overhead; measure in F5].
- The last chunk is shorter; length comes from the header, so padding is not
  needed and length extension is not possible.
- Seeking to byte `b`: `chunk = b / chunk_size`, decrypt from that chunk. No
  whole-file pass is required for streaming.

## 6. Metadata encryption

Names, paths and MIME types are encrypted in the index with `index_key` using
XChaCha20-Poly1305 and a random 24-byte nonce stored alongside the ciphertext
(AAD = row id + column tag). Sizes and timestamps stay plaintext so the list
can be sorted without decrypting every row.

## 7. Key backup and recovery

- The master key is backed up to the Telegram channel as a message, wrapped
  with a key derived from a user passphrase (Argon2id, salt random 16 B,
  parameters [HIPOTESIS] memory 64 MiB, iterations 3, parallelism 1 — measure in
  F5 and record in `docs/PERFORMANCE.md`).
- Recovery requires the passphrase; there is no reset path.
- The backup message is named so the app can find it again; it contains no
  plaintext key material.

## 8. What we do not do

- No TDENC2/TDENC1 read or write compatibility (plan §23 approval item).
- No end-to-end encryption against Telegram itself.
- No key material in logs, crash reports, analytics or artifacts.
- No plaintext key in the APK, in resources, or in the repository.

## 9. Threat model (summary)

| Adversary | Protected? |
| --- | --- |
| Someone with the phone, app locked | Yes — keys in Keystore |
| Someone with the Telegram account | Yes for encrypted files (random names, sealed bytes) |
| Someone with the phone, app unlocked | No — same as any unlocked device |
| Passphrase recovery without passphrase | No |
