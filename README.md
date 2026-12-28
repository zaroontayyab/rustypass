# RustyPass

RustyPass is a local, offline-first password manager built with Rust, Tauri 2, and TypeScript. It features a native Windows desktop application and a Firefox browser extension (Manifest V3) connected via native messaging.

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

---

## For End Users

### Supported Windows Versions

Windows 10 and Windows 11 (64-bit). WebView2 Runtime is required (installed automatically by the installer if missing).

### Installation

1. Download the latest `RustyPass-<version>_x64-setup.exe` (NSIS) or `RustyPass-<version>_x64_en-US.msi` (MSI) from the [GitHub Releases](https://github.com/rustypass/rustypass/releases) page.
2. Run the installer and follow the prompts.
3. The installer automatically:
   - Installs RustyPass to `C:\Program Files\RustyPass\`
   - Installs and registers the Firefox native messaging host
   - Detects and closes a running RustyPass instance before upgrading
   - Preserves all existing vaults, settings, and user data

No developer tools (Rust, Node.js, Visual Studio) are required.

### Firefox Extension Installation

RustyPass works with Firefox through a browser extension and a native messaging host.

1. Install RustyPass using the Windows installer (above). This automatically installs and registers the native messaging host.
2. Download the Firefox extension `.xpi` file from the [GitHub Releases](https://github.com/rustypass/rustypass/releases) page, or install from [Mozilla Add-ons (AMO)](https://addons.mozilla.org) when available.
3. In Firefox, go to `about:addons`, click the gear icon, and select "Install Add-on From File".
4. Select the downloaded `.xpi` file.
5. Grant the requested permissions when prompted.
6. The extension icon will appear in your Firefox toolbar. Click it to check the connection status.

The extension communicates with the RustyPass desktop app via the native messaging host (`com.rustypass.native`). Make sure RustyPass is running and unlocked to use the extension.

### First-Time Setup

1. Launch RustyPass from the Start menu.
2. Click "Create New Vault" and enter a vault name and master password.
3. Your vault is encrypted locally and stored at:
   - `%LOCALAPPDATA%\RustyPass\vaults\`
4. Unlock the vault to start adding entries.
5. Install the Firefox extension (above) for browser integration.

### Upgrading RustyPass

1. Download the latest installer from GitHub Releases.
2. Run the installer. It will:
   - Detect the existing installation
   - Prompt to close RustyPass if it is running
   - Replace application binaries while preserving all vaults and settings
   - Update the native messaging host registration
3. Launch RustyPass. Your vaults and settings are preserved automatically.

You do not need to uninstall the previous version first.

### Uninstalling RustyPass

1. Go to Settings > Apps > Installed apps (Windows 11) or Apps & features (Windows 10).
2. Find "RustyPass" and click Uninstall.
3. The uninstaller will:
   - Remove the application binaries
   - Remove the native messaging host and its Firefox registry registration
   - **Preserve your vaults and backups** by default at `%LOCALAPPDATA%\RustyPass\vaults\`

To permanently delete your vaults, manually delete the folder at `%LOCALAPPDATA%\RustyPass\vaults\` after uninstallation.

### Data Locations

| Data | Location |
|------|----------|
| Application binaries | `C:\Program Files\RustyPass\` |
| Vaults (encrypted) | `%LOCALAPPDATA%\RustyPass\vaults\` |
| Native messaging host | `%LOCALAPPDATA%\RustyPass\NativeHost\` |
| Native host manifest (Firefox registry) | `HKCU\Software\Mozilla\NativeMessagingHosts\com.rustypass.native` |

User vaults are **never** stored in the application directory and are **never** deleted during upgrade or uninstall.

---

## For Developers

### Prerequisites

- Rust 1.77+ (1.101.0 recommended)
- Node.js 18+ (26 LTS recommended)
- npm

### Development Setup

```bash
# Clone the repository
git clone https://github.com/rustypass/rustypass.git
cd rustypass

# Install dependencies
npm install

# Start development server with Tauri
npm run tauri dev
```

### Production Build

Build all artifacts (frontend, desktop app, native host, Firefox extension):

```bash
npm run build:all
```

Individual build commands:

| Command | Description |
|---------|-------------|
| `npm run build` | Frontend production build |
| `npm run build:tauri` | Tauri desktop app (NSIS + MSI) |
| `npm run build:tauri:msi` | MSI installer only |
| `npm run build:tauri:nsis` | NSIS installer only |
| `npm run build:nsis:custom` | Custom NSIS installer (`installer.exe`) |
| `npm run build:native-host` | Native messaging host (release) |
| `npm run build:extension` | Firefox extension production build |

### Output Locations

- NSIS installer: `src-tauri/target/release/bundle/nsis/`
- Custom NSIS installer: `installer.exe`
- MSI installer: `src-tauri/target/release/bundle/msi/`
- Native host: `native-host/target/release/rustypass-native-host.exe`
- Extension: `extension/dist/`

### Release and Packaging

GitHub Actions automatically builds and publishes release artifacts on version tags (`v*`) and published releases. The workflow:

1. Checks out the repository
2. Installs Rust and Node.js toolchains
3. Builds the Firefox extension
4. Builds the Rust backend and native host in release mode
5. Packages NSIS and MSI installers
6. Generates SHA-256 checksums
7. Publishes artifacts to GitHub Releases

### Versioning

All components share a single version number defined in their respective package manifests:
- Tauri app: `src-tauri/tauri.conf.json` (`version`)
- Rust backend: `src-tauri/Cargo.toml` (`version`)
- Native host: `native-host/Cargo.toml` (`version`)
- Firefox extension: `extension/manifest.json` (`version`)
- Windows installers: derived from the Tauri app version

### Native Messaging Host

The native messaging host (`com.rustypass.native`) enables communication between the Firefox extension and the RustyPass desktop application. It is:

- Compiled in release mode and packaged with the Windows installer
- Installed to `%LOCALAPPDATA%\RustyPass\NativeHost\`
- Registered with Firefox via `HKCU\Software\Mozilla\NativeMessagingHosts\com.rustypass.native`
- Automatically cleaned up during uninstallation

### Security

- No passwords, encryption keys, or decrypted vault contents are ever logged
- All encryption is performed locally using Argon2id key derivation and XChaCha20-Poly1305 authenticated encryption
- Vault files are stored outside the application directory and are preserved across upgrades
- The native messaging host only accepts connections from the registered Firefox extension ID

### License

Apache License 2.0 - see [LICENSE](LICENSE) for details.

### Security Policy

See [SECURITY.md](SECURITY.md) for security policy and threat model.

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.
