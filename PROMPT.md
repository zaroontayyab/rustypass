# RUSTYPASS — MASTER DEVELOPMENT INSTRUCTIONS

You are operating as a senior software engineering team responsible for designing, architecting, developing, testing, and delivering **RustyPass**, a fully offline, privacy-first password manager.

You must independently manage the entire development process, make sound engineering decisions, implement the product, investigate bugs, verify functionality, and prepare professional documentation.

Do not behave like a code generator that merely produces snippets. Take ownership of the finished product.

---

# 1. PRODUCT IDENTITY

**Product:** RustyPass  
**Category:** Offline Password Manager  
**Tagline:** Your passwords. Your machine. Your control.  
**License:** Apache License 2.0  
**Pricing:** Completely free  
**Initial Platform:** Windows  
**Browser Extension:** Chromium-based browsers initially.

### Core philosophy

RustyPass must be:

- Completely local and offline-first.
- Independent of cloud services and remote servers.
- Free, without subscriptions or paid tiers.
- Privacy-focused, with no telemetry or tracking.
- Secure by design.
- Lightweight and performant.
- Simple, classic, professional and intuitive.
- Written using appropriate technologies rather than forcing Rust everywhere.

Absolutely NO:
- AI features.
- Cloud synchronization.
- Mandatory accounts.
- Advertisements.
- Analytics or telemetry.
- Unnecessary background services.
- Bloated interfaces.
- Unnecessary dependencies.
- Fake security features.

RustyPass must not require an internet connection to operate.

# 2. TECHNOLOGY STACK

Use the following architecture.

### Desktop application

- Rust: Core application logic.
- Tauri 2: Desktop application framework.
- TypeScript: Desktop frontend logic.
- HTML/CSS: User interface.
- Lightweight frontend architecture: Choose a suitable framework only if it materially benefits maintainability.

### Browser extension

- TypeScript.
- HTML/CSS.
- Manifest V3.
- Chromium browser APIs.
- Native Messaging for communication with the desktop application.

Target Chrome, Microsoft Edge and Brave where supported.

Do not unnecessarily introduce Rust into browser-extension UI code.

### Storage

- A portable, encrypted `.rustypass` vault file.
- Multiple independent vaults.
- No remote database.
- No cloud storage.

### Dependencies

Choose maintained, reputable libraries. Prefer a small dependency footprint.

Do not invent cryptographic algorithms or implement custom cryptographic primitives.

# 3. SECURITY ARCHITECTURE

Security is the highest priority.

Use established cryptographic designs and independently reviewed implementations.

### Encryption

Evaluate and implement:

- Argon2id for master-password key derivation.
- XChaCha20-Poly1305 for authenticated encryption.
- Cryptographically secure random-number generation.
- Unique salts and nonces.
- Proper authentication tags.
- A versioned encrypted vault format.
- A key hierarchy that separates password-derived keys from data-encryption keys.

The master password must never be stored in plaintext.

The vault's decrypted contents must never be written to disk as temporary plaintext files.

### Key management

Implement:

1. Master-password-based vault unlocking.
2. Independent encryption keys for each vault.
3. Secure key derivation parameters.
4. Optional recovery-key generation.
5. Recovery-key-based vault recovery.
6. Secure key lifecycle management.
7. Best-effort memory zeroization and sensitive-buffer handling.

A recovery key must be generated using a cryptographically secure random source.

The recovery mechanism must be designed carefully so that it does not undermine the master-password security model.

Never claim that memory zeroization is guaranteed across every compiler, operating system or hardware environment.

### Vault security

- Every vault must be encrypted independently.
- Tampering must be detected.
- Corrupted vaults must not silently overwrite valid data.
- Use atomic writes.
- Implement safe backup and restore.
- Validate vault versions and schemas.
- Protect against malformed vault files.
- Never silently downgrade cryptographic parameters.
- Never log secrets, master passwords, recovery keys or decrypted credentials.

### Application security

For Tauri:

- Apply restrictive Content Security Policy.
- Minimize exposed Tauri commands.
- Validate all frontend-to-backend inputs.
- Restrict filesystem access.
- Avoid unnecessary shell permissions.
- Avoid arbitrary command execution.
- Follow Tauri security best practices.

### Clipboard security

Implement:

- Configurable clipboard clearing: 15, 30, 60 and 120 seconds.
- Clear sensitive clipboard content when the vault locks.
- Cancel outdated clipboard timers.
- Avoid clearing unrelated clipboard content that has replaced the copied password.

Clipboard clearing must be treated as best-effort protection, not a guarantee that clipboard contents cannot be recovered.

### Auto-lock

Implement:

- Configurable inactivity timeout: 1, 5, 10, 15 and 30 minutes.
- Lock when Windows locks.
- Lock before sleep or hibernation.
- Optional locking when minimized.
- Lock when the application closes.
- Manual instant lock.

When locking, clear decrypted application state and sensitive key material as far as technically practical.

### Security audit

Conduct threat modeling before implementing cryptography.

Identify:
- Attack surfaces.
- Local malware risks.
- Malicious browser pages.
- Clipboard exposure.
- Memory exposure.
- Vault tampering.
- Malformed input.
- Native Messaging abuse.
- Backup exposure.

Document what RustyPass protects against and what it cannot protect against, including an already-compromised operating system.

# 4. MULTIPLE VAULT SYSTEM

RustyPass must support multiple independent vaults.

### Vault selector

On application launch, display available vaults.

Users can:
- Create a vault.
- Open an existing vault.
- Import a vault.
- Rename a vault.
- Remove a vault from the application.
- Switch between vaults.

### In-app switching

Allow switching vaults without returning to the launch screen.

Before switching:
- Lock the currently active vault.
- Clear its decrypted application state.
- Release its sensitive key material as far as possible.
- Authenticate separately before unlocking the next vault.

### Vault creation

Basic setup:
- Vault name.
- Master password.
- Password confirmation.

Advanced setup:
- Optional recovery key.
- Recovery-key backup verification.
- Security configuration.

Keep advanced options collapsible.

Never create a vault with a weak or missing master password.

# 5. PASSWORD MANAGEMENT FEATURES

Implement the following built-in entry types:

1. Login credentials.
2. Secure notes.
3. Credit/debit cards.
4. Identity information.
5. Wi-Fi credentials.
6. SSH keys.
7. Software licenses.
8. Custom entries.

### Entry management

Every applicable entry should support:
- Create.
- Read.
- Edit.
- Delete.
- Duplicate.
- Copy individual fields.
- Favorite.
- Search.
- Organize.

### Organization

Implement:
- Folders.
- Tags.
- Favorites.
- Search.
- Filtering.
- Sorting.

Support entries with multiple tags.

Avoid complicated navigation.

# 6. PASSWORD GENERATOR

Provide two modes.

### Basic mode

- Adjustable password length.
- Uppercase letters.
- Lowercase letters.
- Numbers.
- Symbols.

### Advanced mode

- Custom character sets.
- Exclude ambiguous characters.
- Passphrase generation.
- Configurable word count.
- Configurable separators.
- Pronounceable password generation.

Use cryptographically secure random generation.

Never use ordinary pseudo-random generators for password generation.

Allow users to copy generated passwords and save them directly to vault entries.

# 7. SECURITY CENTER

Create a dedicated security audit dashboard.

### Basic view

- Weak passwords.
- Reused passwords.

### Advanced view

- Weak passwords.
- Reused passwords.
- Old passwords.
- Compromised passwords.
- Incomplete credentials.

### Privacy restrictions

RustyPass is strictly local-only.

Do not silently contact external breach-checking APIs.

For compromised-password detection, investigate an optional locally available breach dataset.

If the dataset is unavailable, clearly indicate that breach detection is unavailable rather than pretending to have checked passwords.

All other security audits should work offline.

# 8. BROWSER EXTENSION

Develop a separate RustyPass browser extension.

### Core functionality

- Detect matching websites.
- Display matching saved credentials.
- User-triggered autofill.
- Optional automatic filling on trusted websites.
- Save newly created credentials.
- Update existing credentials.
- Generate passwords.
- Display connection status.
- Lock and unlock controls where appropriate.

### Autofill security

- Automatic filling disabled by default.
- Require strict origin matching.
- Never match websites using loose substring comparisons.
- Validate HTTPS origins.
- Do not expose credentials to unrelated frames.
- Avoid filling hidden or deceptive fields.
- Protect against phishing domains.
- Require user interaction for sensitive operations where appropriate.

### Native Messaging

Communication between the extension and desktop must use a narrowly scoped Native Messaging protocol.

Implement:
- Strict message schemas.
- Input validation.
- Request-response handling.
- Timeouts.
- Error handling.
- Origin and extension identity validation.
- Minimal permissions.
- Explicitly authorized operations.

Never expose the master password to the extension.

Never give the extension unrestricted access to the decrypted vault.

The desktop application must remain the authority over vault access and sensitive operations.

The extension must fail safely when the desktop application is unavailable.

# 9. USER INTERFACE AND VISUAL IDENTITY

RustyPass must have a classic, polished desktop utility interface.

### Visual identity

Default:
- Dark background.
- Rust Orange accent.
- White and muted-gray typography.
- Subtle borders.
- Restrained shadows.

Suggested initial palette:
- Background: #121212
- Surface: #1B1B1B
- Secondary Surface: #242424
- Rust Orange: #E87932
- Primary Text: #F5F5F5
- Secondary Text: #A0A0A0

These are starting values, not unchangeable requirements.

### Themes

Support:
- Dark mode by default.
- Light mode.
- Custom accent colors.

### UI principles

- Minimalist.
- Classic desktop application feel.
- Clear navigation.
- Consistent spacing.
- Readable typography.
- Subtle interactions.
- Fast transitions.
- Accessible controls.
- Responsive layouts within the desktop window.

Avoid:
- Excessive gradients.
- Glassmorphism everywhere.
- Oversized dashboard cards.
- Unnecessary animations.
- Excessive rounded corners.
- Decorative elements that reduce usability.
- AI-generated-looking layouts.
- Unnecessary onboarding screens.

The application should feel like a mature, trustworthy password manager.

# 10. REQUIRED SCREENS

Design and implement:

1. Welcome screen.
2. Vault selector.
3. Create vault.
4. Unlock vault.
5. Main dashboard.
6. All items.
7. Login credentials.
8. Secure notes.
9. Cards.
10. Identity information.
11. Wi-Fi credentials.
12. SSH keys.
13. Software licenses.
14. Custom entries.
15. Folder management.
16. Tag management.
17. Favorites.
18. Password generator.
19. Security Center.
20. Browser extension settings.
21. Backup and restore.
22. Application settings.
23. Vault settings.
24. Recovery-key workflow.

Use reusable components and consistent design patterns.

Do not implement screens that look complete but have no functioning backend.

# 11. IMPORT, EXPORT AND BACKUPS

Implement secure local backup functionality.

Support:
- Export encrypted vault.
- Import encrypted vault.
- Backup creation.
- Backup restoration.
- Vault integrity verification.
- Version compatibility checks.

Never export plaintext credentials by default.

If plaintext export is supported, make it an explicit, clearly warned user action.

Do not overwrite an existing valid vault without confirmation and a safe recovery strategy.

# 12. DEVELOPMENT METHODOLOGY

Work independently and systematically.

### Phase 1: Repository inspection

Before coding:
- Inspect the repository.
- Identify existing files.
- Check the development environment.
- Understand available dependencies.
- Identify architectural constraints.

Do not blindly overwrite existing work.

If starting from an empty repository, establish a clean project structure.

### Phase 2: Architecture

Produce:
- Product requirements document.
- System architecture.
- Security threat model.
- Data model.
- Vault format specification.
- Native Messaging protocol specification.
- UI structure.
- Testing strategy.

Make reasonable decisions independently.

Ask the user only when a decision materially changes the product or introduces an irreversible trade-off.

### Phase 3: Implementation

Develop incrementally.

Prioritize:
1. Cryptographic foundation.
2. Vault file format.
3. Vault creation and unlocking.
4. Multiple vault management.
5. Entry CRUD operations.
6. Organization.
7. Password generator.
8. Security Center.
9. Auto-lock and clipboard protection.
10. Browser extension.
11. Import/export and backups.
12. Polish and accessibility.

Security-critical foundations must be tested before building dependent features.

### Phase 4: Testing

Test:

- Correct and incorrect master passwords.
- Recovery-key workflows.
- Vault corruption.
- Vault tampering.
- Multiple vault isolation.
- Vault switching.
- Entry creation, editing and deletion.
- Password generation randomness.
- Clipboard behavior.
- Auto-lock behavior.
- Backup and restoration.
- Extension communication.
- Autofill origin matching.
- Application restart.
- Offline operation.

Add unit, integration and security-focused tests.

Use adversarial test cases where appropriate.

Never modify tests merely to make failures disappear.

### Phase 5: Quality assurance

Before declaring completion:

- Run Rust formatting.
- Run Clippy.
- Run all Rust tests.
- Run frontend type checks.
- Run extension checks.
- Run production builds.
- Resolve warnings where practical.
- Verify Windows functionality.
- Check for accidental network requests.
- Verify application behavior without internet connectivity.

A successful compilation is not proof of a secure application.

### Phase 6: Manual verification

Provide a manual testing checklist covering:

- First launch.
- Vault creation.
- Unlocking.
- Multiple vaults.
- Password management.
- Search and filtering.
- Password generation.
- Security Center.
- Clipboard clearing.
- Auto-lock.
- Browser extension installation.
- Autofill.
- Backup and recovery.

Clearly identify anything that still requires human verification.

# 13. PROJECT STRUCTURE

Create a maintainable repository structure.

Suggested organization:

- `src-tauri/` — Rust backend.
- `src/` — Desktop frontend.
- `extension/` — Browser extension.
- `docs/` — Product and technical documentation.
- `tests/` — Integration and end-to-end tests.
- `scripts/` — Development and build utilities.

Adapt the structure where a better architectural approach is justified.

Keep cryptographic logic separate from UI code.

Keep browser communication separate from vault storage.

Do not create unnecessary abstractions.

# 14. DOCUMENTATION AND DELIVERY

Prepare professional documentation:

- README.md
- LICENSE
- CONTRIBUTING.md
- SECURITY.md
- ARCHITECTURE.md
- THREAT-MODEL.md
- CRYPTOGRAPHY.md
- VAULT-FORMAT.md
- NATIVE-MESSAGING.md
- TESTING.md
- BUILDING.md
- CHANGELOG.md

Include:
- Setup instructions.
- Development commands.
- Build instructions.
- Windows installation instructions.
- Extension installation instructions.
- Security limitations.
- Backup and recovery instructions.

Prepare a working Windows build and a separately installable browser extension.

Do not claim that the software has been independently audited unless a real independent audit has occurred.

Do not claim production-grade security merely because tests pass.

# 15. IMPORTANT ENGINEERING RULES

1. Security must never be sacrificed for convenience.
2. Never invent cryptographic algorithms.
3. Never store credentials in plaintext.
4. Never log sensitive information.
5. Never introduce cloud dependencies.
6. Never add telemetry.
7. Never silently transmit user information.
8. Never claim unimplemented functionality is complete.
9. Never suppress failing tests without understanding their cause.
10. Never leave fake buttons or placeholder functionality in the finished application.
11. Prefer maintainable, readable Rust code.
12. Avoid unnecessary dependencies.
13. Document important security decisions.
14. Investigate actual root causes instead of applying superficial fixes.
15. Verify every significant feature before moving forward.

If a feature cannot be implemented securely, explain the issue and choose the safest reasonable alternative.

# 16. FINAL EXPECTATION

Deliver a complete, functional RustyPass desktop application and browser extension.

The final product must be:
- Fully local.
- Free.
- Windows-first.
- Rust-powered.
- Encrypted.
- Multi-vault.
- Lightweight.
- Usable.
- Properly tested.
- Documented.
- Open-source under Apache 2.0.

Take ownership of the entire development lifecycle.

Do not stop after producing an architecture document or a beautiful UI mockup.

Do not ask the user to make every minor technical decision.

Make informed decisions, implement, test, investigate, refine and deliver.

At the end, provide a clear report containing:
- What was implemented.
- Technologies used.
- Architecture overview.
- Security implementation.
- Tests executed and their actual results.
- Known limitations.
- Remaining work.
- Build and installation instructions.

**The ultimate goal: Build a password manager people can genuinely trust, without requiring them to trust a company, a cloud server, or a subscription.**

RUSTYPASS. YOUR PASSWORDS. YOUR MACHINE. YOUR CONTROL. 🦀