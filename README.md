<p align="center"><img src=".github/wiz-mark.svg" width="96" height="96" alt=""></p>
<h1 align="center">TermWiz</h1>
<p align="center">Keep PowerShell, WSL, Bash and other shells side by side in one window.</p>

## Install

**Windows, Linux and macOS · ExeWiz 0.5.0 or later**

Download [TermWiz-Setup.ewz](https://github.com/BatchRouter/TermWiz/releases/latest/download/TermWiz-Setup.ewz) and verify it against [SHA256SUMS](https://github.com/BatchRouter/TermWiz/releases/latest/download/SHA256SUMS). In a terminal with [ExeWiz](https://github.com/BatchRouter/ExeWiz/releases/latest) on your PATH, run this from the download folder.

```sh
ewiz install TermWiz-Setup.ewz
```

Open **TermWiz** and check that your shell prompt appears.

[Manual](https://batchrouter.github.io/DocWiz/termwiz/) · [Download TermWiz](https://batchrouter.github.io/TermWiz/#download) for Windows, Linux or macOS. Compare the SHA-256 checksum with the release manifest before opening a file. The Windows and Linux builds are unsigned. The Mac app is ad hoc signed without notarization and Gatekeeper may block it.

You can also open the unsigned package in ExeWiz or download the script for your system, verify it and run `.\install.ps1` in PowerShell or `sh install.sh` on Linux and macOS. Both scripts check the downloaded file against the release checksums.

| System | Installer | Without installing |
| --- | --- | --- |
| Every system, with [ExeWiz](https://github.com/BatchRouter/ExeWiz) | [TermWiz-Setup.ewz](https://github.com/BatchRouter/TermWiz/releases/latest/download/TermWiz-Setup.ewz) |  |
| Windows x64 | [Setup](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-windows-x64-setup.exe) | [ZIP](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-windows-x64.zip) |
| Windows ARM64 | [Setup](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-windows-arm64-setup.exe) | [ZIP](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-windows-arm64.zip) |
| macOS 11 or later | [Disk image](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-universal.dmg), [Package](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-universal.pkg) | [Apple silicon](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-apple-silicon.tar.gz), [Intel](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-intel.tar.gz) |
| Linux x64 | [DEB](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.deb), [RPM](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.rpm) | [AppImage](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.AppImage), [tar.gz](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.tar.gz) |
| Linux ARM64 | [DEB](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-arm64.deb), [RPM](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-arm64.rpm) | [AppImage](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-arm64.AppImage), [tar.gz](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-arm64.tar.gz) |

Also in the release: [install.sh](https://github.com/BatchRouter/TermWiz/releases/latest/download/install.sh), [install.ps1](https://github.com/BatchRouter/TermWiz/releases/latest/download/install.ps1), [SHA256SUMS](https://github.com/BatchRouter/TermWiz/releases/latest/download/SHA256SUMS). AppImage update metadata for [x64](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.AppImage.zsync) and [ARM64](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-arm64.AppImage.zsync) is also available.

Use Windows with ConPTY, Linux with a graphical session, glibc 2.35+ and OpenGL, or macOS 11 or later. For a portable copy, extract the archive and run `termwiz.exe`, `./termwiz` or `TermWiz.app`. Linux AppImages also need execute permission.

![Vim editing a Rust program beside its output in a second Bash pane](docs/workspace.png)

## Quick start

Open the shell picker next to **New tab**. Pick a program, or use its grid icon to open it next to your current shell. Use **Settings → Profiles** to set the default, clone an existing profile or add a trusted executable. Add one argument per field. For example, choose your local SSH executable and add the destination as a single argument. Authentication stays with your SSH client.

| Action | Default shortcut |
| --- | --- |
| New tab / close pane | Ctrl+Shift+T / W |
| Split right / below | Ctrl+Shift+E / O |
| Next pane / zoom pane | Ctrl+Shift+J / Z |
| Switch tabs | Ctrl+Tab or Ctrl+1 through 9 |
| Commands / find / quick copy | Ctrl+Shift+P / F / G |
| Copy selection / paste | Ctrl+Shift+C / V |
| Settings | Ctrl+, |
| Focus mode / full screen | Ctrl+Shift+M / F11 |

Use Command for app shortcuts on Mac. Ctrl+C without a selection sends an interrupt on Windows and Linux. Hold Shift to select when a terminal program captures the mouse. Esc closes dialogs or exits focus mode. Commands includes Save workspace, Restart shell, Save transcript and Lock input. Saved workspaces reopen fresh shells, without restoring processes, command history or the current directory of a running shell.

**Settings → Window** controls the shared Wiz appearance. In builds with DesignWiz 0.9 or later, **Show settings borders** in ShellWiz draws outlines around the settings sidebar and groups in TermWiz. Use **Settings → Colors** for the terminal itself. On Windows 11, `./scripts/check-frame.ps1 -Program ./target/release/termwiz.exe` checks all three frame styles in a temporary profile.

![Wiz window controls](docs/frame.png)

## Features

**Using multiple windows.** Each window keeps the settings it opened with. For example, changing zoom in one window preserves snippets saved in another. If two windows edit the same setting or collection, the first save wins. TermWiz warns the other window and keeps its edits temporary for that session. Copy any unsaved snippets before reopening the app. Profiles and the default shell are saved together.

[Explore 100 features](docs/features.md) including custom ANSI colors, keyboard remapping, profile environments, snippets, adjustable scrollback, regex search, workspaces and split views. Settings changes save locally. The app has no telemetry, shell history database or cloud account. Read the [security notes](SECURITY.md) before using custom profiles.

![TermWiz palette and ANSI settings](docs/colors.png)

`termwiz --list-profiles` shows discovered and saved profiles. `termwiz --profile "Command Prompt"` selects one. `termwiz .` opens the default profile in the current folder where supported. If the requested profile or folder is unavailable, the window shows an error and starts no shell. Check the name or path, or choose **New tab** for a fresh shell. Duplicate, Reopen and saved workspaces skip unavailable panes. A window containing only launch errors cannot replace a saved workspace. WSL profiles request the Linux home directory by default. TermWiz hosts terminal programs. Other graphical terminal emulators do not embed as tabs.

## Research and testing

[Design references](docs/features.md#research-and-design-choices) and [release checks and limitations](docs/releases/0.1.0.md). The screenshots come from the Linux smoke test under Xvfb.

## Build from source

Use Rust stable (tested with Rust 1.100.1 and 1.101.0), Git and platform build tools. On Windows use the Rust MSVC toolchain with Visual Studio C++ Build Tools, or MinGW with windres. On macOS install Xcode Command Line Tools. On Ubuntu install build-essential, pkg-config, libxcb1-dev, libxkbcommon-dev, libwayland-dev, libgl1-mesa-dev and libx11-dev.

```sh
git clone https://github.com/BatchRouter/TermWiz.git
cd TermWiz
cargo build --release --locked
cargo test --release --locked
cargo fmt --all -- --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo run --release --locked
```

For GUI checks use PowerShell 7 with `./scripts/smoke.ps1 -Program ./target/release/termwiz.exe -Extended` and optionally `-Distribution` with an installed WSL name. On Ubuntu use `TERMWIZ_EXTENDED=1 xvfb-run -a -s '-screen 0 1360x900x24' bash scripts/smoke-linux.sh target/release/termwiz` with xdotool, Vim, Python 3 and GDK 3 installed.

### Live development

Each launch starts a real shell. Use a disposable account with harmless startup scripts and close other terminal jobs before testing. Save all work before editing. On Windows, a rebuild can close the old window without prompting.

Check out [CoreWiz](https://github.com/BatchRouter/CoreWiz) beside TermWiz. From the CoreWiz folder, run [live mode](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/live.md) with Python 3.10 or later in a POSIX shell.

```sh
python3 scripts/live.py TermWiz --from .. --folder ../TermWiz
```

On Windows, replace `python3` with `py -3`. Save a source change and check the new window after the rebuild. Close the window to stop the watcher.

## The Wiz family

[CoreWiz](https://github.com/BatchRouter/CoreWiz) supplies per-user paths and atomic saves. [DesignWiz](https://github.com/BatchRouter/DesignWiz) supplies the header, palettes, settings layout, controls, typography and native window integration. [BuildWiz](https://github.com/BatchRouter/BuildWiz) provides packaging metadata, dependency notices and the reusable build workflow. Explore [StartWiz](https://batchrouter.github.io/StartWiz/) and [BatchRouter](https://batchrouter.com).

## Website and packaging

With BuildWiz and DesignWiz beside this checkout, run `PRODUCT=TermWiz CHECK=scripts/site.py python3 ../BuildWiz/scripts/website.py ../DesignWiz out/site` with Python 3.11+. The builder reads the screenshots and numbered feature guide from `docs/` and checks every asset link against the release notes. DesignWiz supplies the product header, footer, error page, icon and local Inter font. The Pages workflow uses the DesignWiz revision pinned in BuildWiz.

BuildWiz creates the multi-platform ExeWiz package from the release archives. BuildWiz generates the PowerShell and Unix installers from `packaging/app.toml` and includes their hashes in `SHA256SUMS`. Push a version tag on the tested main commit to publish the packages. Run the website workflow after publication to show the new downloads.

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE) and the bundled third-party notices. This desktop app is independent of WezTerm’s similarly named Rust crate.
