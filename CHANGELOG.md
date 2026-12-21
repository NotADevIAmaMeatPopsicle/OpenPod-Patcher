# Changelog

All notable changes to **OpenPod Patcher** are recorded in this file.

## [Unreleased]

### Added
- **Boot & BIOS Studio + Steam Deck Repo Integration (`src/bootscreen.rs`, `src/backend.rs`, `src/main.rs`):**
  - Added a dedicated **Boot & BIOS Screens** tab with a built-in **Steam Deck Repo (`steamdeckrepo.com`) Browser** (search, sort by Trending / Most Liked / Most Downloaded / Newest, parallelized thumbnail loading, and 1-click **Download** or **Install (ADB)**).
  - Added **Paste URL** support (`https://steamdeckrepo.com/post/...` or direct `.webm`/`.mp4`/`.gif` URLs) and local video file picking.
  - Added an `ffmpeg`-powered **Video -> Android `bootanimation.zip` Converter** (configurable 720p/1080p, Fit Letterbox or Fill 16:9 Crop, 15/24/30 fps, Play-Once-Hold-Last or Continuous Loop, max duration, packed as uncompressed `STORE` ZIPs with valid `desc.txt`).
  - Hardened `validate_bootanimation_zip()` to verify root `desc.txt`, frame count, and uncompressed `STORE` entries, and added a `/system` free-space pre-flight check before pushing via ADB root.
  - Added a hardware-verified **Qualcomm `SPLASH!!` RLE24 BGR888 BIOS Splash Packer, Flash & Restore** (`mmcblk0p31`, `32.6 MiB`) with byte-for-byte tested encoding, one-time stock `splash` backup, and automatic `1920x1080` poster frame extraction.
- **Light-First Bento Workbench UI Redesign (`src/main.rs`, `assets/pod-hero.png`):**
  - Rebuilt the UI with an airy Light Mode default (`#F4F5F2` canvas, pure white rounded cards, pastel readiness tiles) plus a matching Dark Mode pill switch, left-aligned sidebar navigation, meaningful **Easy | Advanced** modes (unlocking **Device Tweaks**, studio conversion controls, Wireless ADB bar, and per-partition backup/restore), embedded SP8096 dark obsidian hardware hero card, 4-stage vector boot progress track, responsive **2/3-column Apps & Stacks** with category filter pills, responsive **2/3/4-column Steam Deck Repo gallery** with true 16:9 aspect-preserving thumbnail crops, and a collapsible bottom activity/log bar.
  - Added Dark Mode surface-elevation, visible border-outline (`#44524C` / `#485851`), and muted-text contrast (`#B0BEB7`) polish so cards, inputs, and buttons read cleanly in both themes.
- **ART AOT App Optimizer (`opt_aot_optimize`, `spawn_aot_optimize`, `src/backend.rs`, `src/main.rs`):** Added a one-click **Optimize Apps (ART AOT)** button and automatic `speed-profile` compilation after provisioning (`cmd package compile -m speed-profile -f -a --secondary-dex`), plus AC power + full battery reporting (`ac=1`, `status=5`, `level=100`) so Android's background `bg-dexopt` job runs automatically (credit `@birwin88`).
- **Auto-hide bottom taskbar option (`opt_autohide_taskbar`, `src/backend.rs`, `src/main.rs`):** Enabled by default in Easy Mode and toggleable in Advanced Mode. Switches Android 15's persistent 3-button taskbar to the auto-hiding transient gesture bar (`com.android.internal.systemui.navbar.gestural`, `navigation_mode=2`, `immersive.full=*` when paired with status bar hiding).
- **Custom Bootscreen (`bootanimation.zip`) installer & restore (`src/backend.rs`, `src/main.rs`):** Added a `bootanimation.zip` file picker, optional auto-apply during Clean Install / Upgrade / Provision, one-click **Install Bootscreen Now (ADB)** to `/system/product/media/bootanimation.zip` (with ZIP header validation, SELinux context restore, and automatic one-time `.bak` stock backup), and **Restore Stock Bootscreen** over ADB root.
- **OpenPod Conference (`v1.0.0`) in Android TV App Picker (`src/catalog.rs`):** Added the standalone Android TV `openpod-tv.apk` (`io.openpod.tv`, `NotADevIAmaMeatPopsicle/OpenPod-Conference`) under Utilities & Casting, bringing the curated Android TV catalog to 34 apps.
- **Full-scale HDMI media volume (`src/backend.rs`):** `opt_tv_perf_ui` now sets `STREAM_MUSIC` volume to `15/15` (`0 dB`) during TV provisioning to match `OpenPod-Android`.

### Changed
- **Unified OpenPod suite branding (`src/main.rs`, `src/catalog.rs`, `assets/icon.png`, `assets/icon.ico`, `README.md`):** Renamed app title and documentation to **OpenPod Patcher**, updated the app icon to the shared **OpenPod** seed-pod mark, updated the HTTP `User-Agent` to `OpenPod-Patcher/<version>`, and updated cross-project links to **OpenPod Hub**, **OpenPod Android**, **OpenPod Linux**, and **OpenPod Conference**.
- **Removed legacy Linux OpenPod entries (`src/linux_catalog.rs`):** Removed the deprecated `openpod` Linux server and `openpod-fleet` entries now that `OpenPod Conference` (`v1.0.0`) ships as a standalone Android TV APK, bringing the Linux Apps & Docker catalog to 20 items.

## [0.2.2] - 2026-12-08

### Added
- **Android TV UI responsiveness defaults (`opt_tv_perf_ui`):** Enabled by default in Easy Mode and toggleable in Advanced Mode. Applies `0.5x` window/transition/animator scales and disables UI click sounds (`sound_effects_enabled 0`) to match `Solstice-Pod-Android`.
- **OpenPod in Linux Apps & Docker catalog:** Added **OpenPod Collaboration Server** (`:8080 / :8443`, static ARM64 binary + `openpod.service` systemd unit + runtime codecs/tools) and **OpenPod Fleet Controller** (`:8090` Docker Compose stack), bringing the curated Linux catalog to 22 items.
- Added `CHANGELOG.md` and `linux_catalog` unit tests.

### Fixed
- **PoE+ / Ethernet IP detection in ADB polling:** Falls back from `wlan0` to `eth0` so wired Ethernet Pods display their LAN IP in Connected Pods.

### Changed
- Replaced the legacy `Solstice-Pod-Tool/0.1` HTTP `User-Agent` header in catalog downloads with `Pod-Patcher/<version>`.

---

## [0.2.1] - 2026-12-03

### Changed
- Switched Linux Docker provisioning to official **Docker CE + Compose v2** (`iptables-legacy`) for zstd OCI container image compatibility.
- Updated `README.md` Linux image release links to `linux-v0.1.1`.
- Added `CONTRIBUTING.md`, `NOTICE.md`, `.gitattributes`, and DCO/hygiene CI workflow.

---

## [0.2.0] - 2026-11-28

### Added
- **Mainline Linux 6.12 LTS target support:** Added **Linux Desktop (Debian 12 XFCE)** and **Linux Server (Debian 12 + Docker)** OS targets with both **RAM-Boot Test (`fastboot boot`)** and **Flash Persistent Linux to eMMC (`boot` + `system`)**.
- **Linux Apps & Docker Stack Picker:** Added 20 curated ARM64 APT apps and 1-click Docker Compose stacks deployed over native SSH (`SSH_ASKPASS`).

---

## [0.1.0] - 2026-11-24

### Added
- Initial standalone Rust GUI (`eframe` / `egui`) for **Mersive Solstice Pod Gen3 (`SP8096`)**:
  - Automatic Android Platform Tools download and live USB/Fastboot/ADB self-checks.
  - Easy Mode and Advanced Mode provisioning for **Solstice-Pod-Android** (Android 15 / LineageOS 22.2).
  - Clean Install, Keep-Data Upgrade, and auto-resume flash state (leaving `persist`, `modem`, and `bt_firmware` untouched).
  - 33-app vetted Android TV App Picker fetching directly from upstream releases.
  - Wireless ADB connect bar and SHA-256 verified Backup & Restore.
