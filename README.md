<div align="center">

<img src="packaging/arch/skylauncher.svg" width="112" alt="SkyLauncher icon">

# SkyLauncher

**An independent desktop launcher for Minecraft: Java Edition.**

Create separate profiles for your worlds and mods, install Minecraft versions and loaders, and manage your skins in one place. Available for Windows and Arch Linux, with a Spanish-language interface.

![Rust](https://img.shields.io/badge/Rust-UI-7aaae2?style=flat-square)
![Python](https://img.shields.io/badge/Python-engine-74c96b?style=flat-square)
![Arch Linux](https://img.shields.io/badge/Arch-x86__64-f2c14e?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-8b9bb3?style=flat-square)

</div>

## What you can do

- Play with local profiles or a Microsoft account; each new local profile has its own worlds and mods.
- Install Minecraft versions, snapshots, and Fabric, Forge, NeoForge, or Quilt where supported.
- Browse and manage mods from Modrinth, or import your own JAR files.
- Preview and save skins. Compatible loaders can enable local skins through CustomSkinLoader; SkinsRestorer servers can use skins published through MineSkin.

> [!NOTE]
> Local profiles do not grant access to Realms or authenticated servers. Local skins are visible on your own client only unless supported by a server or plugin. Publishing a skin to MineSkin makes its texture URL public.

## Download

Get the installer or packages from [the latest release](https://github.com/T4skor/SkyLauncher/releases/latest).

- **Windows 10 or 11:** Run the installer, or extract the entire portable ZIP and open `SkyLauncher.exe`. Python is included. The downloads are unsigned, so Windows SmartScreen may show a prompt.
- **Arch Linux:** Download both `.pkg.tar.zst` files from the same release and install them together:

  ```bash
  sudo pacman -U ./python-minecraft-launcher-lib-8.0-1.1-any.pkg.tar.zst ./skylauncher-0.4.1-1-x86_64.pkg.tar.zst
  skylauncher
  ```

The Arch package uses system Python and a system keyring; a Java runtime compatible with your Minecraft version may also be needed. Packages target Arch Linux, not other Linux distributions. SkyLauncher is **not on AUR**.

## Build on Arch Linux

If you prefer building the package yourself (requires `yay` for one Python dependency):

```bash
sudo pacman -S --needed git base-devel rust desktop-file-utils
yay -S --needed python-minecraft-launcher-lib
git clone https://github.com/T4skor/SkyLauncher.git
cd SkyLauncher
python packaging/arch/build-local.py --output-dir "$PWD/dist/arch-build-local"
sudo pacman -U dist/arch-build-local/skylauncher-0.4.1-1-x86_64.pkg.tar.zst
skylauncher
```

Use a new output directory if `dist/arch-build-local` already exists. If the AUR dependency fails its checksum check, see the [verified local alternative](docs/arch-package.md#if-falla-python-minecraft-launcher-lib-en-yay). No project virtual environment is needed after installing the package. A compatible Java runtime may be required to run Minecraft.

## Run from source

Requires Rust with Cargo, Python 3.10 or later, and a Linux desktop session:

```bash
git clone https://github.com/T4skor/SkyLauncher.git
cd SkyLauncher
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
cargo run --release --locked
```

For Windows packaging, see [the build guide](docs/windows-build.md). Microsoft sign-in returns from the browser automatically when an approved application ID is configured. See [Microsoft sign-in setup](docs/microsoft-session.md) to supply an ID for your build.

## Documentation

[Arch packaging](docs/arch-package.md) · [Profiles, mods & skins](docs/loaders-profiles-skins.md) · [Microsoft sessions](docs/microsoft-session.md)

SkyLauncher is licensed under the [MIT License](LICENSE) and is not affiliated with Mojang or Microsoft.
