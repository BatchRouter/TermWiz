<h1><img src="assets/termwiz.svg" width="38" alt=""> TermWiz</h1>

Keep PowerShell, WSL, Bash and other command-line programs side by side in one native Rust window.

## Install

[Website](https://batchrouter.github.io/TermWiz/) · [TermWiz-Setup.ewz](https://github.com/BatchRouter/TermWiz/releases/latest/download/TermWiz-Setup.ewz) · [Unix installer](https://github.com/BatchRouter/TermWiz/releases/latest/download/install.sh)

Open the unsigned package in [ExeWiz](https://github.com/BatchRouter/ExeWiz/releases/latest) 0.5.0 or later, or run `ewiz install TermWiz-Setup.ewz` after verifying the download. The Unix installer checks the downloaded archive against the release’s SHA-256 checksums. On Linux it creates a launcher and installs `~/.local/bin/termwiz`. On macOS it installs `~/Applications/TermWiz.app`. To choose a release, run `sh install.sh --version v0.1.2` or a newer version.

Get the [latest release](https://github.com/BatchRouter/TermWiz/releases/latest). Check the [SHA256SUMS](https://github.com/BatchRouter/TermWiz/releases/latest/download/SHA256SUMS) before launching. The Windows and Linux builds are unsigned. The Mac app is ad hoc signed and has no Apple notarization.

- **Windows x64** · Extract the [ZIP](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-windows-x64.zip) and open `termwiz.exe`. Use a current Windows 10 or Windows 11 installation with ConPTY.
- **Linux x64** · Extract the [tar.gz](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-linux-x64.tar.gz) and run `./termwiz` from the extracted folder. Tested on Ubuntu 24.04 with X11. Requires glibc 2.39 or later, a graphical session and OpenGL.
- **macOS** · Extract the [Apple silicon](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-apple-silicon.tar.gz) or [Intel](https://github.com/BatchRouter/TermWiz/releases/latest/download/termwiz-macos-intel.tar.gz) archive. Move TermWiz.app to Applications. Gatekeeper may block the downloaded build. You can also build from source below.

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

**Settings → Window** controls the shared Wiz appearance. Use **Settings → Colors** for the terminal itself. On Windows 11, `./scripts/check-frame.ps1 -Program ./target/release/termwiz.exe` checks all three frame styles in a temporary profile.

![Wiz window controls](docs/frame.png)

## Features

[Explore 100 features](docs/features.md) including custom ANSI colors, keyboard remapping, profile environments, snippets, adjustable scrollback, regex search, workspaces and split views. Settings changes save locally. The app has no telemetry, shell history database or cloud account. Read the [security notes](SECURITY.md) before using custom profiles.

![TermWiz palette and ANSI settings](docs/colors.png)

`termwiz --list-profiles` shows discovered and saved profiles. `termwiz --profile "Command Prompt"` selects one. `termwiz .` opens the default profile in the current folder where supported. WSL profiles request the Linux home directory by default. TermWiz hosts terminal programs. Other graphical terminal emulators do not embed as tabs.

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

## The Wiz family

[CoreWiz](https://github.com/BatchRouter/CoreWiz) supplies per-user paths and atomic saves. [DesignWiz](https://github.com/BatchRouter/DesignWiz) supplies the header, palettes, settings layout, controls, typography and native window integration. [BuildWiz](https://github.com/BatchRouter/BuildWiz) provides packaging metadata, dependency notices and the reusable build workflow. Explore [StartWiz](https://batchrouter.github.io/StartWiz/) and [BatchRouter](https://batchrouter.com).

## Website and packaging

With BuildWiz and DesignWiz beside this checkout, run `PRODUCT=TermWiz CHECK=scripts/site.py python3 ../BuildWiz/scripts/website.py ../DesignWiz out/site` with Python 3.11+. The builder reads the screenshots and numbered feature guide from `docs/` and checks every asset link against the release notes. DesignWiz supplies the product header, footer, error page, icon and local Inter font. The Pages workflow uses the DesignWiz revision pinned in BuildWiz.

BuildWiz creates the multi-platform ExeWiz package from the release archives. BuildWiz generates the Unix installer from `packaging/app.toml` and includes its hash in `SHA256SUMS`. Push a version tag on the tested main commit to publish the packages. Run the website workflow after publication to show the new downloads.

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE) and the bundled third-party notices. This desktop app is independent of WezTerm’s similarly named Rust crate.
