# RustyPass

RustyPass is a local, offline-first password manager built with Rust, Tauri 2, and TypeScript.

## Features

- Completely local and offline-first
- Argon2id + XChaCha20-Poly1305 encryption
- Multiple independent vaults
- All entry types: logins, notes, cards, identities, Wi-Fi, SSH keys, licenses, custom
- Password generator
- Security center
- Auto-lock and clipboard security
- Browser extension (Manifest V3) with native messaging
- Dark/light themes

## Build

### Prerequisites

- Rust 1.77+
- Node.js 18+
- npm

### Development

```bash
npm install
npm run tauri dev
```

### Production Build

```bash
npm run build
cd src-tauri
cargo build --release
```

## License

Apache License 2.0 - see [LICENSE](LICENSE) for details.

## Security

See [SECURITY.md](SECURITY.md) for security policy and threat model.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.
