# DevKit

A pocket workbench for developers and sysadmins: 26 tools in one Android app, written in **Rust** with a **[Slint](https://slint.dev)** interface that follows Google's **Material 3 Expressive** design.

No accounts, no ads, no analytics. Most tools work entirely on the device; the network tools only contact the host you enter or the DNS server you choose.

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Built with Slint](https://slint.dev/logo/made-with-slint-badge.svg)](https://slint.dev)
[![Target SDK](https://img.shields.io/badge/Android-SDK%2026--35-green.svg)](android/app/build.gradle)

## Screenshots

<p align="center">
  <img src="assets/screenshots/01_home.png" width="24%" alt="Home, dark theme" />
  <img src="assets/screenshots/02_smart_paste.png" width="24%" alt="Smart Paste suggestions" />
  <img src="assets/screenshots/03_password.png" width="24%" alt="Password Generator" />
  <img src="assets/screenshots/04_number_base.png" width="24%" alt="Number Base with a bit editor" />
</p>
<p align="center">
  <img src="assets/screenshots/05_home_light.png" width="24%" alt="Home, light theme" />
  <img src="assets/screenshots/06_color.png" width="24%" alt="Color Converter" />
  <img src="assets/screenshots/07_diff.png" width="24%" alt="Diff Studio" />
  <img src="assets/screenshots/08_settings.png" width="24%" alt="Settings" />
</p>

## Smart Paste

Copy something, tap **Smart Paste**, and DevKit recognizes it and offers the right tool, already filled in. It knows JWTs, cURL commands, URLs, IP addresses and CIDR blocks, timestamps, cron expressions, colors, JSON, YAML, Base64, UUIDs, numbers in any base, percent-encoded text, `otpauth://` links and domains. Typing or pasting into the search bar works too.

## Shortcuts, languages and tablets

- Touch and hold the DevKit icon to jump straight to one of your first four favorite tools.
- DevKit speaks English and Italian. It follows the system language unless you pick one in Settings.
- On tablets and other wide screens, tools show input and output side by side.

## Tools

### Network

- **Subnet Calculator**: network, broadcast, host range, netmask and wildcard for any IPv4 block.
- **HTTP Client**: send requests, read status, timings, headers and formatted JSON, import and export cURL commands.
- **LAN Scout**: find devices on your network, scan known services or custom port ranges, and pass an open port to the HTTP Client or TLS Inspector.
- **TLS Inspector**: protocol, cipher, trust verdict, host name match and the whole certificate chain with expiry countdowns.
- **DNS Lookup** *(new)*: A, AAAA, CNAME, MX, NS, TXT, SOA, CAA and reverse lookups through Cloudflare, Google, Quad9 or your network's own server.
- **Cheat Sheet** *(new)*: searchable HTTP status codes, ports, Unix signals and exit codes, available offline.

### Security

- **Password Generator** *(new)*: passwords, BIP-39 word phrases, hex and Base64 tokens, with their entropy.
- **Hash Calculator**: MD5, SHA-1, SHA-256, SHA-512, BLAKE2b and BLAKE3, and a check against an expected digest.
- **UUID Generator**: v1, v4 and v7, up to 50 at a time.
- **JWT Decoder**: header, claims, algorithm and expiry. Signatures are shown, not verified.
- **Chmod Calculator**: permission grid with setuid, setgid and sticky bits.

### Data

- **Base64**, **GZip** and **JSON / YAML**: convert in both directions.
- **Code Formatter**: JSON, YAML, XML, SQL and TOML.
- **Number Base** *(new)*: binary, octal, decimal and hex, signed or unsigned up to 64 bits, with bits you can tap to flip.
- **URL Inspector** *(new)*: parts and decoded parameters of a link, plus a copy without tracking tags.
- **Text Encoder** *(new)*: URL, HTML, Unicode, hex, binary and ROT13.

### Text & time

- **Timestamp**: Unix time and dates in both directions, with a live clock.
- **Cron Parser**: schedules in plain English and their next runs.
- **Regex Tester**: live matches and capture groups.
- **Diff Studio**: line-by-line comparison and a patch you can copy.
- **Text Toolkit** *(new)*: letter cases such as camelCase and snake_case, line operations and counts.

### Design

- **Color Converter**: HEX, RGB, HSL, HSV and CMYK, with shades.
- **Contrast Checker**: WCAG 2.1 ratings previewed in your own colors.
- **QR Studio**: codes for links, Wi-Fi networks and two-factor secrets, with the live 2FA code.

## Design

The interface is built from Google's published Material 3 Expressive specification:

- **Color**: every role is computed from a seed color with the HCT color system and the 2025 color spec. The seed is the DevKit teal or, on Android 12 and later, your wallpaper color.
- **Motion**: the spring tokens of the expressive motion scheme, with the same stiffness and damping as Jetpack Compose.
- **Shape**: corners morph while you press. Tool icons and the loading indicator use the Material shape library.
- **Type**: Google Sans Flex with rounded terminals, and Google Sans Code for data.

Slint has no Expressive components, so DevKit brings its own in [`crates/ui/ui/components`](crates/ui/ui/components). Themes: system, light, dark, and pure black for OLED screens.

## Performance

Slint draws the whole window for each frame while something moves, so the interface is designed around what a frame costs:

- Transitions move opaque surfaces. No container fades, no rounded clipping, no shadows; those need offscreen layers, which are expensive on Mali and PowerVR GPUs.
- Only the visible screen is drawn, and only the open tool is loaded.
- Scrolling uses Android's own fling curve, from Slint, advanced by the display's vsync. A small change to Slint makes rows that scroll sideways inside a page easy to catch; see [`vendor`](vendor/README.md).
- Disk writes wait until a transition has finished.
- The renderer is chosen per device: Vulkan on Qualcomm Adreno, OpenGL ES elsewhere. You can override it in Settings.

Always judge performance in a release build. See below.

## Install

Signed APKs and app bundles are on the [releases page](https://github.com/M-Tre-Consulting/devkit/releases). Android 8.0 or later, arm64.

## Build

You need stable Rust, the Android SDK (platform 35 and build-tools), an NDK (r29 or later), JDK 17 or later, and:

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk
```

Run on a connected device. `--release` matters: debug builds are much slower.

```bash
cargo apk run --release --target aarch64-linux-android --lib
```

A release build needs a signing key, for example the debug key:

```bash
export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
```

`apksigner` looks for `java` in `PATH`; setting `JAVA_HOME` alone is not enough.

Run on the desktop, which is quicker while working on screens:

```bash
cargo run                         # the app
DEVKIT_START_TOOL=20 cargo run    # open one tool directly
cargo test --workspace            # all tests
```

Releases are built and uploaded from a developer machine:

```bash
scripts/release.sh v0.4.3
```

## Code structure

A Cargo workspace with one crate per layer. The five tool categories are the same everywhere, so everything about a tool is found by its category and name.

```
crates/
├── core/                 Engines and data. No UI, runs and tests on any computer.
│   └── src/
│       ├── catalog.rs        The list of tools: ID, title, category, keywords
│       ├── smart_detect.rs   What Smart Paste recognizes
│       ├── i18n.rs           Translations of text that comes from Rust
│       ├── storage.rs        Settings, favorites, recents, backup
│       ├── theme.rs          Material color schemes
│       ├── shapes.rs         Material shapes and the loading indicator
│       └── tools/{network,security,data,text,design}/
├── ui/                   Slint interface. No logic.
│   └── ui/
│       ├── theme/            Color roles, motion, icons
│       ├── components/       The Expressive component kit
│       ├── api/              Contract between Slint and Rust, one file per category
│       ├── screens/          Home, lists, settings, about, welcome
│       └── tools/{network,security,data,text,design}/
└── platform/             Android services through JNI, with desktop stand-ins
lang/                     Translations, one .po file per language
vendor/                   Slint's runtime with a small patch for nested scrolling
res/                      Android resources: launcher icon, shortcut icons, app name
src/                      The app: connects the crates
├── shell.rs                  Navigation, search, Smart Paste, settings
├── handlers/                 One file per category: calls engines, fills in the UI
└── android.rs                Android entry point
```

### Add a tool

1. Write the engine with its tests in `crates/core/src/tools/<category>/`.
2. Add it to `TOOLS` in `crates/core/src/catalog.rs` with the next free ID. Never reuse or renumber IDs: they are stored on devices.
3. Declare its callback in `crates/ui/ui/api/<category>.slint` and connect it in `src/handlers/<category>.rs`.
4. Create the screen in `crates/ui/ui/tools/<category>/`, based on `ToolPage` with one `Pane` for input and one for output, and list it in `ToolHost` in `crates/ui/ui/app.slint`.
5. Give it an icon in `crates/ui/ui/theme/icons.slint`, and the same icon as `res/drawable/shortcut_<ID>.xml` for the launcher shortcut.
6. Write all text in English, as `@tr("...")` in Slint, and add the translations to the files in `lang/`.

### Add a language

1. Copy `lang/it/LC_MESSAGES/devkit-ui.po` to `lang/<code>/LC_MESSAGES/` and translate each `msgstr`. Keep every `{}`.
2. Add the language to `LANGUAGES` in `crates/core/src/i18n.rs`, and its name to the language choice in `crates/ui/ui/screens/settings.slint`, in the same order.
3. Run `cargo test -p devkit-core`, which checks the file.

## Roadmap

- [x] Two-pane layout on tablets, with input and output side by side
- [x] Launcher shortcuts for favorite tools
- [x] Translations: English and Italian
- [x] Export and import settings
- [x] More text encodings

## License

DevKit is licensed under the [Apache License 2.0](LICENSE). It uses the [Slint UI framework](https://slint.dev) under the Slint Royalty-free Desktop, Mobile, and Web Applications License. [NOTICE](NOTICE) lists all third-party components. The patched Slint source in [`vendor`](vendor/README.md) is not under the Apache License; it keeps Slint's own licenses.

Material Design and Google Sans are trademarks of Google LLC. DevKit is not affiliated with Google.
