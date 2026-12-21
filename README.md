<p align="center">
  <img src="assets/icon.png" width="112" alt="OpenPod Patcher icon">
</p>

<h1 align="center">OpenPod Patcher</h1>

<p align="center">
  Single-file, cross-platform native desktop app (Windows, macOS, Linux) for flashing, upgrading, backing up, and provisioning the <strong>Mersive Solstice Pod Gen3 (<code>SP8096</code>)</strong>.
</p>

Companion GUI tool for **[OpenPod Hub](https://notadeviamameatpopsicle.github.io/OpenPod-Hub/)**, **[OpenPod Android](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Android)** (Android 15 / LineageOS 22.2), **[OpenPod Linux](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Linux)** (Mainline Linux 6.12 LTS), and **[OpenPod Conference](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Conference)** (`v1.0.0` Android TV app) on SP8096, built in pure Rust (`eframe` / `egui`) with zero Python, zero local web servers, and zero external runtime prerequisites.

## Screenshots

| Install & Upgrade (Easy Mode) | App Picker (34 Vetted Upstream Apps) |
| :---: | :---: |
| ![OpenPod Patcher Install and Upgrade tab showing Connected Pods, Wireless ADB, Live Self-Checks, and Clean Install controls](assets/screenshot-install.png) | ![OpenPod Patcher App Picker tab showing vetted open-source and official upstream TV apps](assets/screenshot-apps.png) |

| Backup & Restore (SHA-256 Verified) | Mainline Linux 6.12 LTS (Debian 12 XFCE on SP8096) |
| :---: | :---: |
| ![OpenPod Patcher Backup and Restore tab with SHA-256 verification and factory partition safety lock](assets/screenshot-backup.png) | ![Debian 12 XFCE4 running live on SP8096 Mainline Linux 6.12.22 LTS with Adreno 530 FD530, HDMI audio, Venus 4K, Bluetooth 4.2, Wi-Fi, and Chromium](assets/screenshot-linux-desktop.png) |

## Download

Grab the latest prebuilt single-file executable (Windows x64, macOS Apple Silicon, Linux x64) and `SHA256SUMS.txt` from **[OpenPod Patcher Releases](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Patcher/releases/latest)** (see **[CHANGELOG.md](CHANGELOG.md)** for release history).

> **Unsigned Binary Note:** Prebuilt release binaries are open-source and unsigned (no paid Authenticode or Apple Developer certificate).
> - **Windows:** If Microsoft Defender SmartScreen shows *"Windows protected your PC"*, click **More info -> Run anyway** (or build from source below).
> - **macOS:** Right-click `PodPatcher` and choose **Open** (or build from source below).

## OS Targets

| OS Target | Status | Notes |
| --- | --- | --- |
| **Android 15 TV** (`LineageOS 22.2`) | **Active** | Full clean install, keep-data upgrade, backup/restore, and 34-app vetted App Picker (including `OpenPod`) for **[OpenPod-Android](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Android)** |
| **Linux Desktop** (`Debian 12 XFCE` / `Mainline 6.12 LTS`) | **Active** | Hardware-verified Adreno 530 GPU (Mesa `freedreno FD530`), Dual HDMI (Edge HDMI 1 + Middle HDMI 2 `ADV7533`), audible stereo TV HDMI audio, Venus 4K codec, QCA6174A Wi-Fi, Bluetooth 4.2, Gigabit Ethernet, USB 3.0, Chromium, clean `qcom,pshold` reboot, safe RAM-boot & persistent eMMC install |
| **Linux Server** (`Debian 12 + Docker` / `Mainline 6.12 LTS`) | **Active** | Headless Debian 12 ARM64 with SSH, Gigabit Ethernet, QCA6174A Wi-Fi, Bluetooth 4.2, Venus 4K codec, USB-C COM serial console (`ttyGS0`), and Docker Engine pre-installed |
| **Windows ARM64** | **Work in Progress** | Experimental APQ8096 UEFI / driver research; not ready for flashing yet |

## Main Features

- **Light-First Bento Workbench UI (with Dark Mode):** Clean, airy Light Mode default (`#F4F5F2` canvas, pure white rounded cards, pastel readiness tiles) with a tactile **Light | Dark** switch at the bottom of the sidebar, a dark obsidian **SP8096 Hardware Hero Card** showing live Pod status, and a collapsible bottom activity/log strip that stays tucked away until a job runs.
- **Zero-prereq Setup & Readiness Tiles:** On launch, **Dashboard & Flash** displays live readiness tiles for **Platform Tools** (`adb`/`fastboot`), **OS Images** (`boot`, `recovery`, `system`), and **Video Engine** (`ffmpeg`), plus automatic Windows fastboot USB driver checks. If Android Platform Tools are missing, click **Download Tools** to fetch and extract Google's official release into a space-free local directory automatically.
- **Meaningful Easy Mode vs. Advanced Mode:**
  - **Easy Mode (default):** Focused 4-tab workflow (**Dashboard & Flash**, **Apps & Stacks**, **Boot & BIOS**, **Backup & Restore**) with safe TV defaults (skips setup wizard, hides battery icon and phone status bar, auto-hides the bottom taskbar via transient gesture navigation, locks landscape, disables 12 leftover phone/Mersive apps, sets `0.5x` TV animations, disables click sounds, and sets full-scale `15/15` HDMI media volume). Wireless ADB and USB MTP stay off by default, and Backup/Restore locks out sensitive factory partitions.
  - **Advanced Mode:** Unlocks the dedicated **Device Tweaks** tab (all 10 granular provisioning toggles, **ART AOT App Optimizer**, opt-in **Wireless ADB on port 5555**, and **USB MTP + ADB**), **Boot & BIOS Studio** conversion controls (`1080p`, Fill Crop, FPS, Loop mode, BIOS frame % slider), **Wireless ADB** connect bar and **Provision Only (ADB)** on Dashboard, per-partition backup checkboxes (including `splash` and `aboot`), and confirmed factory-partition restore.
- **Live Pod Detection (USB & Wireless ADB):** Polls every 2 seconds for Pods in **Fastboot** or **Android (ADB)** mode, reads LAN IP addresses from `wlan0` or wired PoE+ `eth0`, and displays live storage, kernel, CEC, and hot-plug status in the **SP8096 Hardware Hero Card** with quick **Fastboot** and **Reboot** controls.
- **Clean Install, Keep-Data Upgrade & 4-Stage Boot Progress:** Flashes `boot`, `recovery`, and `system`, formats `userdata` and `cache` as `ext4` on clean installs, tracks progress visually across **Boot → Recovery → System → Verify**, and runs a pass/fail verification checklist. **Never touches `persist`, `modem`, or `bt_firmware`**, preserving each Pod's factory MAC addresses and calibration.
- **Responsive Apps & Stacks Picker (34 Android TV apps + 20 Linux ARM64 packages/stacks):**
  - **Android 15 TV:** Responsive 2/3-column card grid with top-bar search and category filter pills (`Launchers`, `App Stores`, `Media & Streaming`, `Gaming & Emulation`, `Homelab & Linux`, `Utilities & Casting`). Vanilla default checks only **Projectivy Launcher** and **Aptoide TV**; 32 additional vetted open-source or official upstream apps (`OpenPod`, `Better xCloud`, `Moonlight`, `Just Video Player`, `Wholphin`, `TizenTubeCobalt`, `Nuvio`, `WG Tunnel`, `Termux`, `Tailscale`, `Syncthing`, `Home Assistant`, `Jellyfin`, `Nova Video Player`, `RetroArch`, `DuckStation`, `LocalSend`, `Material Files`, `Obtainium`, `F-Droid`, `FCast`, and more) are opt-in and downloaded straight from official upstream releases. Zero APKs are stored in this repository.
  - **Mainline Linux 6.12 (Desktop & Server):** Switching **OS Target** in the top bar to Linux turns **Apps & Stacks** into **Linux Apps & Docker**, with 20 curated ARM64 APT apps, native installs, and 1-click Docker Compose stacks (`Chromium`, `VLC`, `Kodi`, `MPV`, `RetroArch`, `LibreOffice`, `Docker Engine`, `Tailscale`, `Cockpit`, `Syncthing`, `Samba`, `Portainer CE`, `Uptime Kuma`, `Home Assistant`, `Jellyfin` w/ `/dev/dri` + Venus 4K passthrough, `Homepage`, `FileBrowser`, `Watchtower`) provisioned over native SSH, plus a **Copy Provision Script** button.
- **Boot & BIOS Studio + Steam Deck Repo (`steamdeckrepo.com`) Integration:**
  - **Steam Deck Repo Browser:** Responsive 2/3/4-column gallery with true 16:9 thumbnail crops, parallel thumbnail loading, top-bar search, sort (`Trending`, `Most Liked`, `Most Downloaded`, `Newest`, `Oldest`), pagination, and 1-click **Download** or **Install (ADB)**.
  - **Local Video / URL Converter (`ffmpeg`):** Paste any `steamdeckrepo.com/post/...` link or pick a local `.webm`, `.mp4`, `.gif`, or Android `bootanimation.zip`. Converts videos automatically into uncompressed (`STORE`) Android `bootanimation.zip` archives (720p/1080p, Fit Letterbox or Fill 16:9 Crop, 15/24/30 fps, Play-Once-Hold-Last or Loop), validates `desc.txt` + `STORE` compression, checks `/system/product/media` free space before pushing over ADB root, keeps a one-time `.bak` stock backup, and supports **Restore Stock Bootscreen**.
  - **Hardware-Verified BIOS / Bootloader Splash (`SPLASH!!` RLE24):** Automatically extracts a matching `1920×1080` static poster frame (or converts any custom PNG/JPG/video frame), packs it into SP8096's verified Qualcomm Little Kernel `SPLASH!!` RLE24 BGR888 format (`mmcblk0p31`, `32.6 MiB`), saves a one-time local backup of the Pod's stock `splash` partition, and supports 1-click **Flash BIOS Splash (ADB Root)** and **Restore Stock Splash**.
- **SHA-256 Verified Backup & Restore:** Back up standard partitions (`boot`, `recovery`, `splash`, `persist`, `modem`, `bluetooth`, plus `aboot` in Advanced Mode) over ADB root with a `SHA-256` manifest (`backup-manifest.json`), and restore over Fastboot with automatic `SHA-256` verification before writing.

## Step-by-Step Walkthrough

### 1. Prepare your OS images
Build the three SP8096 Android 15 images (`pod44-los22-boot-signed.img`, `pod44-los22-recovery-signed.img`, `pod-los22-system.simg`) by following **[OpenPod-Android `docs/BUILD.md`](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Android/blob/main/docs/BUILD.md)**, and keep them in a local folder (for example `out/images`).

### 2. Launch OpenPod Patcher & check Readiness Tiles
1. Open **PodPatcher** (`PodPatcher.exe` on Windows, `PodPatcher` on macOS/Linux).
2. Check the three readiness tiles at the top of **Dashboard & Flash**:
   - If **Platform Tools** shows `Missing`, click **Download Tools** once. OpenPod Patcher downloads Google's official zip and extracts it to a space-free path automatically.
   - Open the **Settings** tab and set **OS Images Folder** to the folder containing your three built `.img`/`.simg` files, plus **TV APKs Folder**, **Backups Folder**, and **Bootscreens Cache Folder** if you want custom locations.
   - *(Optional for `.webm` video bootscreens)* Install `ffmpeg` (for example `winget install Gyan.FFmpeg` on Windows or `brew install ffmpeg` on macOS) so the **Video Engine** tile shows `ffmpeg`.

### 3. Put your Solstice Pod Gen3 into Fastboot mode
1. Follow the teardown steps in the **[OpenPod Hub Teardown & Safety Guide](https://notadeviamameatpopsicle.github.io/OpenPod-Hub/safety.html)** to open the bottom cover (4 screws under the rubber feet) and access the internal **`VOL-` (`S3`)** button next to the front USB-C port.
2. Connect a **USB-C data cable** from the Pod's **front USB-C port** to your computer.
3. Hold **`VOL-` (`S3`)**, plug in **12 V power** (or PoE+), keep holding for **3 to 5 seconds**, then release.
4. Within 2 seconds, your Pod appears in the **SP8096 Hardware Hero Card** and top status pill as `Fastboot`.
   - *Windows driver note:* If OpenPod Patcher shows an amber Windows USB driver banner (`VID_18D1&PID_D00D`), open **Device Manager**, right-click the unknown Android device, and choose **Update driver -> Browse my computer -> Let me pick -> Android Bootloader Interface** (from the Google USB Driver).

### 4. *(Optional)* Pick & download TV apps
1. Open the **Apps & Stacks** tab.
2. Use the top search bar or category pills to browse, or keep the clean Vanilla default (**Projectivy Launcher** + **Aptoide TV**).
3. Click **Download Selected** to cache APKs locally for automatic installation after flashing, or **Install (N)** to push immediately to a connected Android Pod.

### 5. Flash Android 15 TV
1. Make sure **OS Target** in the top bar is set to **Android 15 TV** and your Pod is connected in the right-hand **SP8096** card.
2. On **Dashboard & Flash**:
   - **Start Clean Install:** Use for stock Pods or fresh installs. Flashes `boot`, `recovery`, and `system`, formats `userdata` and `cache`, boots into Android 15, applies TV defaults, installs your cached APKs, and runs a pass/fail verification checklist.
   - **Upgrade OS:** Use on already-converted Pods to update `boot`, `recovery`, and `system` without wiping user apps or settings.
3. Watch the 4-stage progress track (**Boot → Recovery → System → Verify**) and expandable bottom log drawer until all checks pass. You can now reassemble the Pod and connect **`HDMI 1`** to your 4K TV.

### 5b. Or run Mainline Linux 6.12 LTS (Desktop or Server)
1. Download the prebuilt Linux images (`pod-linux612-boot-signed.img` + `pod-linux612-desktop-rootfs.simg` or `pod-linux612-server-rootfs.simg`, or `pod-linux612-desktop-usb.img.gz` for USB RAM-boot) from **[OpenPod-Linux `linux-v0.1.1`](https://github.com/NotADevIAmaMeatPopsicle/OpenPod-Linux/releases/tag/linux-v0.1.1)**.
2. Switch **OS Target** in the top bar to **Linux Desktop** or **Linux Server** and point **OS Images Folder** in **Settings** at your downloaded images folder.
3. On **Dashboard & Flash**, choose either:
   - **Run RAM-Boot Test:** Boots Mainline Linux 6.12 straight into RAM via `fastboot boot` (mounts a `LABEL=SP8096_ROOT` USB 3.0 drive if plugged in, leaving Android 15 TV on eMMC completely untouched).
   - **Flash Linux to eMMC:** Flashes only `boot` and `system` (`persist`, `modem`, and `bt_firmware` are never touched, so switching back to Android 15 TV is always reversible; both `.simg` images fit cleanly inside SP8096's `3072 MiB` `system` partition).
4. After boot, log in on Dual HDMI (`pod` / `pod`), connect over SSH (`pod@sp8096-desktop.local` or `pod@sp8096-server.local`), or use the front USB-C COM serial console (`ttyGS0`).
5. Open **Linux Apps & Docker**, enter your Pod's LAN IP, and click **Install Selected via SSH** to push APT apps and 1-click Docker Compose stacks (`Portainer CE`, `Uptime Kuma`, `Home Assistant`, `Jellyfin`, `Homepage`, etc.) directly to `~/stacks/` (with `iptables-legacy` configured automatically).

### 6. Customize Animated Bootscreens & BIOS Splash (Optional)
1. Open the **Boot & BIOS** tab:
   - **Steam Deck Repo:** Browse or search `steamdeckrepo.com` animations and click **Download** (converts and caches locally) or **Install (ADB)** (downloads, converts to uncompressed `STORE` `bootanimation.zip`, and installs to `/system/product/media/bootanimation.zip`).
   - **Local File / URL:** Paste a `steamdeckrepo.com/post/...` link or browse a local `.webm`, `.mp4`, `.gif`, or `bootanimation.zip`.
   - **BIOS Splash (`SPLASH!!`):** Preview the auto-extracted `1920×1080` static frame (or pick any custom PNG/JPG/video frame) and click **Flash BIOS Splash (ADB Root)** to pack into Qualcomm RLE24 BGR888 and flash `mmcblk0p31` (automatically backs up your stock `splash` partition first, with **Restore Stock Splash** anytime).
2. Switch to **Advanced Mode** in the sidebar to tune resolution (`720p`/`1080p`), aspect (`Fit Letterbox` / `Fill Crop`), FPS (`15`/`24`/`30`), loop mode, and BIOS frame extraction position.

### 7. Manage already-enclosed Pods over Wireless ADB (Optional)
If you enabled **Wireless ADB (port 5555)** in **Device Tweaks** (**Advanced Mode**):
1. Switch to **Advanced Mode**, enter the Pod's LAN IP (for example `192.168.x.x:5555`) in the **Wireless ADB** bar on **Dashboard & Flash**, and click **Connect**.
2. Once connected, you can install apps from **Apps & Stacks**, update bootscreens/BIOS splash in **Boot & BIOS**, run **Backup & Restore**, or apply tweaks in **Device Tweaks** without touching the USB-C cable.

### 8. Backup & Restore
- Open the **Backup & Restore** tab to dump partitions (`boot`, `recovery`, `splash`, `persist`, `modem`, `bluetooth`, plus `aboot` in Advanced Mode) with an automatic `SHA-256` manifest (`backup-manifest.json`).
- Restoring verifies every file's `SHA-256` checksum before flashing and keeps sensitive factory partitions locked unless you explicitly switch to **Advanced Mode** and confirm.

## Building from Source

```bash
cargo build --release
```

The standalone executable is written to `target/release/PodPatcher` (or `target/release/PodPatcher.exe` on Windows). On Windows, if your checkout path is deep, set `CARGO_TARGET_DIR=%TEMP%\pod-patcher-target` before building to avoid Windows path-length linker limits.

## License

Apache-2.0. Independent open-source project unaffiliated with Mersive Technologies.
