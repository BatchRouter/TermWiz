use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use wiz_base::folders::{Base, base};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub vars: Vec<(String, String)>,
    pub tint: Option<[u8; 3]>,
}
impl Profile {
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.name.trim().is_empty(), "Name the profile");
        ensure!(
            executable(&self.exe),
            "Choose an absolute path to an executable"
        );
        ensure!(
            self.cwd.as_os_str().is_empty() || (self.cwd.is_absolute() && self.cwd.is_dir()),
            "Starting folder must exist and be absolute"
        );
        ensure!(
            self.args.iter().all(|v| !v.contains('\0')),
            "Invalid argument"
        );
        for (k, v) in &self.vars {
            ensure!(
                !k.is_empty() && !k.contains(['=', '\0']) && !v.contains('\0'),
                "Check the environment variable names and values"
            );
        }
        Ok(())
    }
}
fn executable(path: &Path) -> bool {
    if !path.is_absolute() || !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(windows)]
    {
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    }
}

pub fn discover() -> Vec<Profile> {
    let mut out = vec![];
    let mut add = |name: &str, path: PathBuf, args: Vec<String>| {
        if executable(&path)
            && !out
                .iter()
                .any(|p: &Profile| p.exe == path && p.args == args)
        {
            out.push(Profile {
                name: name.to_string(),
                exe: path,
                args,
                ..Default::default()
            });
        }
    };
    let paths = env::var_os("PATH").unwrap_or_default();
    let find = |n: &str| {
        env::split_paths(&paths)
            .filter(|p| p.is_absolute())
            .map(|p| p.join(n))
            .find(|p| executable(p))
    };
    #[cfg(windows)]
    {
        let sys = PathBuf::from(env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
            .join("System32");
        let pf = PathBuf::from(
            env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into()),
        );
        add("PowerShell 7", pf.join(r"PowerShell\7\pwsh.exe"), vec![]);
        add(
            "Windows PowerShell",
            sys.join(r"WindowsPowerShell\v1.0\powershell.exe"),
            vec![],
        );
        add("Command Prompt", sys.join("cmd.exe"), vec![]);
        let wsl = sys.join("wsl.exe");
        add("WSL", wsl, vec!["--cd".into(), "~".into()]);
        add(
            "Git Bash",
            pf.join(r"Git\bin\bash.exe"),
            vec!["--login".into(), "-i".into()],
        );
        for (name, file) in [
            ("PowerShell", "pwsh"),
            ("Nushell", "nu"),
            ("Elvish", "elvish"),
            ("Bash", "bash"),
            ("Fish", "fish"),
            ("Zsh", "zsh"),
            ("Python", "python"),
            ("Node.js", "node"),
            ("Julia", "julia"),
            ("Xonsh", "xonsh"),
            ("TCC", "tcc"),
            ("Yori", "yori"),
        ] {
            if let Some(p) = find(&format!("{file}.exe")) {
                add(name, p, vec![])
            }
        }
    }
    #[cfg(unix)]
    {
        let mut candidates = Vec::new();
        if let Some(shell) = env::var_os("SHELL") {
            candidates.push(PathBuf::from(shell))
        }
        if let Ok(shells) = fs::read_to_string("/etc/shells") {
            candidates.extend(
                shells
                    .lines()
                    .map(str::trim)
                    .filter(|s| {
                        s.starts_with('/') && !s.ends_with("nologin") && !s.ends_with("/false")
                    })
                    .map(PathBuf::from),
            );
        }
        for n in [
            "zsh", "bash", "fish", "sh", "dash", "ksh", "csh", "tcsh", "nu", "pwsh", "elvish",
            "xonsh", "ash", "yash", "mksh", "python3", "node", "julia", "irb", "lua",
        ] {
            if let Some(path) = find(n) {
                candidates.push(path);
            }
        }
        for path in candidates {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let args = if cfg!(target_os = "macos")
                && matches!(name.as_str(), "zsh" | "bash" | "sh" | "fish")
            {
                vec!["-l".into()]
            } else {
                vec![]
            };
            // Preserve invocation names such as sh and bash even if they point to the same file.
            if let Ok(path) = path
                .parent()
                .unwrap_or(Path::new(""))
                .canonicalize()
                .map(|p| p.join(&name))
            {
                add(&name, path, args)
            }
        }
    }
    out
}

#[cfg(windows)]
pub fn distributions(wsl: PathBuf) -> Vec<Profile> {
    use std::os::windows::process::CommandExt;
    let Ok(data) = std::process::Command::new(&wsl)
        .args(["--list", "--quiet"])
        .creation_flags(0x08000000)
        .output()
    else {
        return vec![];
    };
    if !data.status.success() {
        return vec![];
    }
    decode_wsl(&data.stdout)
        .into_iter()
        .map(|name| Profile {
            name: format!("WSL · {name}"),
            exe: wsl.clone(),
            args: vec!["-d".into(), name, "--cd".into(), "~".into()],
            ..Default::default()
        })
        .collect()
}
#[cfg(any(windows, test))]
fn decode_wsl(bytes: &[u8]) -> Vec<String> {
    let text = if bytes.contains(&0) {
        String::from_utf16_lossy(
            &bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes(*p))
                .collect::<Vec<_>>(),
        )
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('-') && !s.chars().any(char::is_control))
        .map(str::to_owned)
        .collect()
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub default: String,
    pub custom: Vec<Profile>,
    pub snippets: Vec<(String, String)>,
    pub size: f32,
    pub spacing: f32,
    pub padding: f32,
    pub font: PathBuf,
    pub colors: [[u8; 3]; 20],
    pub cursor: usize,
    pub blink: bool,
    pub bright: bool,
    pub dim: f32,
    pub history: usize,
    pub speed: i32,
    pub status: bool,
    pub clock: bool,
    pub pid: bool,
    pub title: bool,
    pub bell: bool,
    pub auto_copy: bool,
    pub paste_right: bool,
    pub warn: bool,
    pub follow: bool,
    pub confirm: bool,
    pub mouse: bool,
    pub scrollbars: bool,
    pub top: bool,
    pub maximized: bool,
    pub width: f32,
    pub height: f32,
    pub shell_theme: bool,
    pub exit_close: bool,
    pub keys: Vec<(String, String)>,
    pub layouts: Vec<(String, Vec<Layout>)>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub title: String,
    pub profiles: Vec<String>,
    pub vertical: bool,
    pub ratio: f32,
}
pub const THEMES: [(&str, [u32; 4]); 8] = [
    ("Lagoon", [0x0c141b, 0xdbe8ed, 0x68e4be, 0x295a61]),
    ("Midnight", [0x101324, 0xdfe7ff, 0x96aeff, 0x35477a]),
    ("Ember", [0x1e1715, 0xffe6d8, 0xffb285, 0x704132]),
    ("Pine", [0x0d1d19, 0xd2f3df, 0x7ce494, 0x285947]),
    ("Graphite", [0x191a1c, 0xeeeeee, 0xeeeeee, 0x56595d]),
    ("OLED", [0, 0xf7f7f7, 0xfbd160, 0x314654]),
    ("Paper", [0xf6f5ef, 0x1f292d, 0x006953, 0xb7d9de]),
    ("Ice", [0xe7f2fc, 0x172842, 0x234bb6, 0xaecaf0]),
];
pub fn rgb(n: u32) -> [u8; 3] {
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}
pub fn theme(i: usize) -> [[u8; 3]; 20] {
    let mut colors = [[0; 3]; 20];
    colors[..4].copy_from_slice(&THEMES[i].1.map(rgb));
    let ansi = if i < 6 {
        [
            0x26323e, 0xff8086, 0x83dfaa, 0xf4cb76, 0x80b9ff, 0xd1a6ff, 0x62dae1, 0xced8e2,
            0x738695, 0xffa4a1, 0xb1f4bd, 0xffe2a1, 0xa6d1ff, 0xe4c6ff, 0x9deef1, 0xffffff,
        ]
    } else {
        [
            0x1a2328, 0xb51b38, 0x08693e, 0x8c5300, 0x174ea0, 0x8b3892, 0x006276, 0x64686a,
            0x555e61, 0xcf2443, 0x19753a, 0x935e00, 0x0e60b1, 0x982784, 0x006786, 0xffffff,
        ]
    };
    colors[4..].copy_from_slice(&ansi.map(rgb));
    colors
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            default: String::new(),
            custom: vec![],
            snippets: vec![],
            size: 16.,
            spacing: 1.28,
            padding: 14.,
            font: PathBuf::new(),
            colors: theme(0),
            cursor: 0,
            blink: true,
            bright: true,
            dim: 0.28,
            history: 10000,
            speed: 3,
            status: true,
            clock: true,
            pid: true,
            title: false,
            bell: true,
            auto_copy: false,
            paste_right: false,
            warn: true,
            follow: true,
            confirm: true,
            mouse: true,
            scrollbars: true,
            top: false,
            maximized: false,
            width: 1100.,
            height: 700.,
            shell_theme: true,
            exit_close: false,
            keys: vec![],
            layouts: vec![],
        }
    }
}
impl Settings {
    pub fn path() -> Result<PathBuf> {
        Ok(base(Base::Local)
            .context("No local settings folder")?
            .join("TermWiz")
            .join("settings.json"))
    }
    pub fn load() -> Result<Self> {
        Self::load_at(&Self::path()?)
    }

    fn load_at(path: &Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut s: Self = serde_json::from_slice(&fs::read(path)?)?;
        s.size = s.size.clamp(9., 42.);
        s.spacing = s.spacing.clamp(1., 2.);
        s.history = s.history.min(100000);
        s.speed = s.speed.clamp(1, 20);
        s.padding = s.padding.clamp(0., 48.);
        s.dim = s.dim.clamp(0., 0.8);
        s.width = s.width.clamp(720., 3840.);
        s.height = s.height.clamp(440., 2160.);
        Ok(s)
    }
    pub fn save(&self, before: &Self) -> Result<()> {
        self.save_at(&Self::path()?, before)
    }

    fn save_at(&self, path: &Path, before: &Self) -> Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        // CoreWiz replaces settings.json atomically. Lock its stable neighbor
        // through the entire read/merge/replace, including the first save.
        let lock = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))?;
        lock.lock()?;
        let mut disk = Self::load_at(path)?;
        disk.merge(before, self)?;
        wiz_base::save::replace(path, &serde_json::to_vec_pretty(&disk)?)?;
        Ok(())
    }

    // Keep a window's running shells and editors stable. Only local changes
    // relative to that window's last save are applied to the latest file.
    fn merge(&mut self, before: &Self, edited: &Self) -> Result<()> {
        // A renamed or removed profile can also change the default shell.
        // Treat these as one choice, even if only one field changed locally.
        if edited.default != before.default || edited.custom != before.custom {
            ensure!(
                (self.default == before.default && self.custom == before.custom)
                    || (self.default == edited.default && self.custom == edited.custom),
                "Another window changed the profiles. Reopen TermWiz to see the saved profiles."
            );
        }
        macro_rules! fields {
            ($($name:ident),+ $(,)?) => {$(
                if edited.$name != before.$name {
                    ensure!(
                        self.$name == before.$name || self.$name == edited.$name,
                        "Another window changed {}. Reopen TermWiz to see the saved settings.",
                        stringify!($name)
                    );
                    self.$name.clone_from(&edited.$name);
                }
            )+};
        }
        fields!(
            default,
            custom,
            snippets,
            size,
            spacing,
            padding,
            font,
            colors,
            cursor,
            blink,
            bright,
            dim,
            history,
            speed,
            status,
            clock,
            pid,
            title,
            bell,
            auto_copy,
            paste_right,
            warn,
            follow,
            confirm,
            mouse,
            scrollbars,
            top,
            maximized,
            width,
            height,
            shell_theme,
            exit_close,
            keys,
            layouts,
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_window_preserves_profiles_snippets_and_later_edits() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.json");
        let original = Settings::default();
        let mut a = original.clone();
        let mut b = original.clone();
        a.custom.push(Profile {
            name: "Test".into(),
            ..Default::default()
        });
        a.default = "Test".into();
        a.snippets.push(("Status".into(), "git status".into()));
        a.save_at(&path, &original)?;
        b.size = 23.;
        b.save_at(&path, &original)?;
        let mut next = a.clone();
        next.clock = !a.clock;
        next.save_at(&path, &a)?;
        let disk = Settings::load_at(&path)?;
        assert!(disk.custom == a.custom && disk.snippets == a.snippets);
        assert_eq!(disk.size, 23.);
        assert_eq!(disk.default, "Test");
        assert_eq!(disk.clock, next.clock);
        Ok(())
    }

    #[test]
    fn conflicting_saves_keep_the_entire_first_edit() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.json");
        let base = Settings::default();
        let mut a = base.clone();
        let mut b = base.clone();
        a.snippets.push(("List".into(), "ls".into()));
        b.snippets.push(("Inspect".into(), "pwd".into()));
        b.size = 34.;
        a.save_at(&path, &base)?;
        let bytes = fs::read(&path)?;
        assert!(b.save_at(&path, &base).is_err());
        assert_eq!(fs::read(&path)?, bytes);
        // A concurrent save of the same value is harmless.
        b.snippets.clone_from(&a.snippets);
        b.save_at(&path, &base)?;
        assert!(Settings::load_at(&path)? == b);
        Ok(())
    }

    #[test]
    fn stale_default_cannot_select_a_removed_profile() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.json");
        let empty = Settings::default();
        let mut with_shell = empty.clone();
        with_shell.custom.push(Profile {
            name: "Local".into(),
            ..Default::default()
        });
        with_shell.save_at(&path, &empty)?;
        empty.save_at(&path, &with_shell)?;
        let mut stale = with_shell.clone();
        stale.default = "Local".into();
        assert!(stale.save_at(&path, &with_shell).is_err());
        assert!(Settings::load_at(&path)? == empty);
        Ok(())
    }

    #[test]
    fn parallel_first_saves_keep_both_edits() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.json");
        let ready = std::sync::Barrier::new(2);
        std::thread::scope(|scope| -> Result<()> {
            let a = scope.spawn(|| {
                let local = Settings {
                    size: 28.,
                    ..Default::default()
                };
                ready.wait();
                local.save_at(&path, &Settings::default())
            });
            let b = scope.spawn(|| {
                let local = Settings {
                    history: 22_222,
                    ..Default::default()
                };
                ready.wait();
                local.save_at(&path, &Settings::default())
            });
            a.join().unwrap()?;
            b.join().unwrap()
        })?;
        let disk = Settings::load_at(&path)?;
        assert_eq!((disk.size, disk.history), (28., 22_222));
        Ok(())
    }

    #[test]
    fn unreadable_newer_settings_are_never_overwritten() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.json");
        fs::write(&path, b"incomplete")?;
        let next = Settings {
            size: 18.,
            ..Default::default()
        };
        assert!(next.save_at(&path, &Settings::default()).is_err());
        assert_eq!(fs::read(&path)?, b"incomplete");
        Ok(())
    }
    #[test]
    fn wsl_names() {
        let b: Vec<_> = "\u{feff}Ubuntu-24.04\r\nDev A\r\n--bad\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(decode_wsl(&b), ["Ubuntu-24.04", "Dev A"]);
        assert_eq!(decode_wsl(b"Alpine\n"), ["Alpine"])
    }
    #[test]
    fn defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(s.confirm && s.warn && !s.auto_copy && !s.paste_right);
        assert!(s == serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap());
    }
    #[test]
    fn no_relative_executables() {
        assert!(
            Profile {
                name: "bad".into(),
                exe: "shell".into(),
                ..Default::default()
            }
            .validate()
            .is_err()
        )
    }
    #[test]
    fn discovery() {
        let ps = discover();
        assert!(!ps.is_empty());
        for p in ps {
            p.validate().unwrap();
        }
    }
}
