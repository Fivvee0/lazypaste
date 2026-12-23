# lazypaste

A fast, lightweight, self-hosted pastebin written in Rust. Built with Salvo and redb. featuring automatic expiration (TTL), and burn-after-reading pastes.

## Features

- Embedded Storage: Zero external database dependencies — uses redb with compact binary serialization (postcard).
- Ephemeral Pastes: Configurable TTL (default: 1 day, max: 7 days) with a background reaper task cleaning expired entries.
- Burn After Reading: Optional max_reads limit that atomically decrements and deletes pastes once exhausted.
- Built-in Protection: Per-IP rate limiting (10 req/min) and payload size limiting (256 KB) on creation endpoints.
- Single Binary: Frontend assets (HTML/CSS) are embedded directly into the release binary via rust-embed.

## Testing
- You need a TLS certificate — for production, use for example [Let's Encrypt](https://letsencrypt.org); for local testing, you can generate trusted certificates with [mkcert](https://github.com):

```bash
mkcert -install
mkdir -p tls
mkcert -cert-file tls/cert.pem -key-file tls/key.pem localhost 127.0.0.1 ::1
```
