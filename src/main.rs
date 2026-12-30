#![cfg_attr(windows, windows_subsystem = "windows")]
mod config;
mod input;
mod paint;
mod session;
mod settings;
mod ui;
use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::Line,
    term::TermMode,
    vte::ansi::{ClearMode, Handler},
};
use config::{Layout, Profile, Settings};
use eframe::egui::{self, Event, Key, ViewportCommand as VC};
use session::Session;
use std::{
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};
use wiz_ui::settings::SettingsState;
const PRODUCT: wiz_ui::Product = wiz_ui::Product::TermWiz;
const ICON: &[u8] = include_bytes!("../assets/termwiz.png");
fn main() {
    let mut args = std::env::args_os().skip(1);
    let arg = args.next();
    if arg.as_deref() == Some("--version".as_ref()) {
        println!("termwiz {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if arg.as_deref() == Some("--list-profiles".as_ref()) {
        let mut profiles = config::discover();
        #[cfg(windows)]
        if let Some(wsl) = profiles.iter().find(|p| p.name == "WSL").cloned() {
            profiles.extend(config::distributions(wsl.exe));
        }
        if let Ok(s) = Settings::load() {
            profiles.extend(s.custom);
        }
        for p in profiles {
            println!("{}\t{}", p.name, p.exe.display())
        }
        return;
    }
    let mut profile = None;
    let mut folder = None;
    match arg.as_ref().and_then(|s| s.to_str()) {
        Some("--profile") => {
            profile = Some(
                args.next()
                    .and_then(|n| n.into_string().ok())
                    .unwrap_or_default(),
            )
        }
        Some("--help") => {
            println!("termwiz [folder | --profile NAME | --list-profiles | --version]");
            return;
        }
        _ => folder = arg.map(PathBuf::from),
    }
    let (s, error) = match Settings::load() {
        Ok(s) => (s, None),
        Err(e) => (
            Settings::default(),
            Some(format!("Settings unavailable. Saving disabled. {e}")),
        ),
    };
    let icon = eframe::icon_data::from_png_bytes(ICON).unwrap();
    let options = eframe::NativeOptions {
        viewport: wiz_ui::frameless(egui::ViewportBuilder::default())
            .with_title("TermWiz")
            .with_icon(icon)
            .with_app_id("com.batchrouter.TermWiz")
            .with_inner_size([s.width, s.height])
            .with_min_inner_size([720., 440.])
            .with_maximized(s.maximized)
            .with_drag_and_drop(true),
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    if let Err(e) = wiz_ui::start::run(
        "TermWiz",
        options,
        Box::new(move |cc| {
            Ok(Box::new(App::new(
                cc.egui_ctx.clone(),
                s,
                error,
                profile,
                folder,
            )))
        }),
    ) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
struct Tab {
    panes: Vec<Session>,
    at: usize,
    name: String,
    vertical: bool,
    ratio: f32,
    zoom: bool,
    pin: bool,
    color: usize,
}
impl Tab {
    fn new(p: Session) -> Self {
        Self {
            panes: vec![p],
            at: 0,
            name: String::new(),
            vertical: true,
            ratio: 0.5,
            zoom: false,
            pin: false,
            color: 0,
        }
    }
    fn pane(&self) -> &Session {
        &self.panes[self.at]
    }
    fn title(&self, s: &Settings) -> String {
        let p = self.pane();
        if !self.name.is_empty() {
            self.name.clone()
        } else if s.title && !p.title.is_empty() {
            p.title.clone()
        } else {
            p.profile.name.clone()
        }
    }
    fn layout(&self) -> Option<Layout> {
        let profiles: Vec<_> = self
            .panes
            .iter()
            .filter(|p| !p.unavailable)
            .map(|p| p.profile.name.clone())
            .collect();
        (!profiles.is_empty()).then(|| Layout {
            title: self.name.clone(),
            profiles,
            vertical: self.vertical,
            ratio: self.ratio,
        })
    }
}
#[derive(PartialEq, Clone, Copy)]
enum Overlay {
    Commands,
    Rename,
    Workspace,
    Quick,
    Find,
}
/// What a dialog is asking. Whatever it is about stays as it is until the answer.
enum Question {
    Close { whole: bool },
    CloseOthers,
    Quit,
    Restart,
    Paste(String),
    Insert(String),
    DeleteProfile(usize),
    Reset,
}
struct App {
    question: Option<Question>,
    ctx: egui::Context,
    s: Settings,
    saved: Settings,
    can_save: bool,
    changed: Option<Instant>,
    profiles: Vec<Profile>,
    wsl: Option<mpsc::Receiver<Vec<Profile>>>,
    tabs: Vec<Tab>,
    at: usize,
    closed: Vec<Layout>,
    settings: bool,
    pages: SettingsState,
    editor: Option<(Option<usize>, Profile)>,
    capture: Option<String>,
    overlay: Option<Overlay>,
    query: String,
    focus_field: bool,
    choice: usize,
    case: bool,
    regex: bool,
    word: bool,
    find_error: String,
    notices: wiz_ui::Toasts,
    focus: bool,
    quitting: bool,
    fullscreen: bool,
    menu_open: bool,
    quick: Vec<String>,
    drag: Option<usize>,
    font: PathBuf,
}
impl App {
    fn new(
        ctx: egui::Context,
        s: Settings,
        error: Option<String>,
        profile: Option<String>,
        folder: Option<PathBuf>,
    ) -> Self {
        configure(&ctx, &s);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let mut app = Self {
            question: None,
            ctx,
            saved: s.clone(),
            s,
            can_save: error.is_none(),
            changed: None,
            profiles: vec![],
            wsl: None,
            tabs: vec![],
            at: 0,
            closed: vec![],
            settings: false,
            pages: Default::default(),
            editor: None,
            capture: None,
            overlay: None,
            query: String::new(),
            focus_field: false,
            choice: 0,
            case: false,
            regex: false,
            word: false,
            find_error: String::new(),
            notices: Default::default(),
            focus: false,
            quitting: false,
            fullscreen: false,
            menu_open: false,
            quick: vec![],
            drag: None,
            font: PathBuf::new(),
        };
        if let Some(reason) = error {
            app.notices.push(wiz_ui::Toast::new(reason).error());
        }
        app.discover();
        app.top();
        #[cfg(windows)]
        if let Some(name) = profile
            .as_ref()
            .unwrap_or(&app.s.default)
            .strip_prefix("WSL · ")
            .filter(|n| !n.is_empty() && !n.starts_with('-'))
            && let Some(wsl) = app.profiles.iter().find(|p| p.name == "WSL")
        {
            app.profiles.push(Profile {
                name: format!("WSL · {name}"),
                exe: wsl.exe.clone(),
                args: vec!["-d".into(), name.into(), "--cd".into(), "~".into()],
                ..Default::default()
            });
        }
        match app.starting_profile(profile.as_deref(), folder) {
            Ok(p) => app.new_tab(p),
            Err(message) => {
                let pane = Session::unavailable(&app.s, message);
                app.tabs.push(Tab::new(pane));
            }
        }
        app
    }

    fn starting_profile(
        &self,
        name: Option<&str>,
        folder: Option<PathBuf>,
    ) -> Result<Profile, String> {
        let mut p = match name {
            Some(name) if name.trim().is_empty() => {
                return Err("Supply a profile name after --profile or choose New tab.".into());
            }
            Some(name) => self
                .profiles()
                .find(|p| p.name == name)
                .cloned()
                .ok_or_else(|| {
                    "Profile unavailable. Choose a shell from New tab or check --list-profiles."
                        .to_owned()
                })?,
            None => self.default_profile(),
        };
        if let Some(path) = folder {
            p.cwd = path
                .canonicalize()
                .ok()
                .filter(|dir| dir.is_dir())
                .ok_or_else(|| {
                    "Starting folder unavailable. Check the path or choose New tab.".to_owned()
                })?;
        }
        Ok(p)
    }
    fn discover(&mut self) {
        self.profiles = config::discover();
        #[cfg(windows)]
        if let Some(wsl) = self
            .profiles
            .iter()
            .find(|p| p.name == "WSL")
            .map(|p| p.exe.clone())
        {
            let (tx, rx) = mpsc::channel();
            self.wsl = Some(rx);
            let ctx = self.ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(config::distributions(wsl));
                ctx.request_repaint();
            });
        }
    }
    fn profiles(&self) -> impl Iterator<Item = &Profile> {
        self.profiles.iter().chain(self.s.custom.iter())
    }
    fn default_profile(&self) -> Profile {
        self.profiles()
            .find(|p| p.name == self.s.default)
            .or_else(|| self.profiles().next())
            .cloned()
            .unwrap_or(Profile {
                name: "No shell found".into(),
                ..Default::default()
            })
    }
    fn notice(&mut self, s: impl Into<String>) {
        self.notices.push(wiz_ui::Toast::new(s));
        self.ctx.request_repaint_after(Duration::from_secs(5))
    }
    fn tab(&self) -> &Tab {
        &self.tabs[self.at]
    }
    fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.at]
    }
    fn pane(&self) -> &Session {
        self.tab().pane()
    }
    fn current(&mut self) -> &mut Session {
        let t = self.tab_mut();
        &mut t.panes[t.at]
    }
    fn new_tab(&mut self, p: Profile) {
        self.tabs
            .push(Tab::new(Session::start(&self.ctx, p, &self.s)));
        self.at = self.tabs.len() - 1;
        self.settings = false;
    }
    fn split(&mut self, vertical: bool, p: Profile) {
        if self.tab().panes.len() >= 4 {
            self.notice("Four panes per tab. Open another tab to add more.");
            return;
        }
        let pane = Session::start(&self.ctx, p, &self.s);
        let t = self.tab_mut();
        t.vertical = vertical;
        t.zoom = false;
        t.at = t.panes.len();
        t.panes.push(pane)
    }
    fn save_workspace(&mut self, name: String) {
        let layouts: Vec<_> = self.tabs.iter().filter_map(Tab::layout).collect();
        if layouts.is_empty() {
            self.notice("Open a shell profile before saving a workspace.");
            return;
        }
        self.s.layouts.retain(|(n, _)| *n != name);
        self.s.layouts.push((name, layouts));
        self.notice("Workspace saved");
    }
    fn open_layout(&mut self, l: Layout) {
        let ps: Vec<_> = l
            .profiles
            .iter()
            .take(4)
            .filter_map(|n| self.profiles().find(|p| &p.name == n).cloned())
            .collect();
        if ps.len() != l.profiles.len() || ps.is_empty() {
            self.notice("A shell profile in this layout is missing");
            return;
        }
        self.new_tab(ps[0].clone());
        for p in ps.into_iter().skip(1) {
            self.split(l.vertical, p)
        }
        let t = self.tab_mut();
        t.name = l.title;
        t.ratio = l.ratio.clamp(0.2, 0.8);
    }
    fn close_tab(&mut self, i: usize) {
        if let Some(layout) = self.tabs.remove(i).layout() {
            if self.closed.len() >= 20 {
                self.closed.remove(0);
            }
            self.closed.push(layout);
        }
        if self.tabs.is_empty() {
            self.new_tab(self.default_profile())
        } else if i < self.at || self.at == self.tabs.len() {
            self.at -= 1;
        }
    }
    fn close(&mut self, whole: bool, manual: bool) {
        let t = self.tab();
        let whole = whole || t.panes.len() == 1;
        if manual
            && (t.pin
                || (self.s.confirm
                    && if whole {
                        t.panes.iter().any(Session::running)
                    } else {
                        self.pane().running()
                    }))
        {
            self.question = Some(Question::Close { whole });
        } else {
            self.close_now(whole)
        }
    }
    fn close_now(&mut self, whole: bool) {
        if whole {
            if self.tabs.len() == 1 {
                self.quit()
            } else {
                self.close_tab(self.at)
            }
        } else {
            let t = self.tab_mut();
            t.panes.remove(t.at);
            t.at = t.at.min(t.panes.len() - 1);
            t.zoom = false;
        }
    }
    fn quit(&mut self) {
        self.quitting = true;
        self.ctx.send_viewport_cmd(VC::Close)
    }
    fn top(&self) {
        self.ctx.send_viewport_cmd(VC::WindowLevel(if self.s.top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        }))
    }
    fn copy(&mut self, text: String) {
        if !text.is_empty() {
            self.ctx.copy_text(text);
            self.notice("Copied to clipboard")
        }
    }
    fn paste(&mut self, t: String) {
        if t.len() > 1024 * 1024 {
            self.notice("Paste exceeds the 1 MiB limit");
            return;
        }
        if self.s.warn && session::risky(&t) {
            self.question = Some(Question::Paste(t));
            return;
        }
        self.send_paste(&t)
    }
    fn send_paste(&mut self, t: &str) {
        let text = session::paste_text(
            t,
            self.pane().term.mode().contains(TermMode::BRACKETED_PASTE),
        );
        self.send(text)
    }
    fn send(&mut self, text: String) {
        let follow = self.s.follow;
        self.current().input(text, follow)
    }
    fn overlay(&mut self, o: Overlay) {
        self.overlay = Some(o);
        self.focus_field = true;
        self.choice = 0;
        self.query.clear();
        self.find_error.clear();
        if o == Overlay::Rename {
            self.query = self.tab().name.clone()
        }
        if o == Overlay::Quick {
            let re=regex::Regex::new(r#"https?://[^\s<>"']+|[\w.%-]+@[\w.-]+|(?:\d{1,3}\.){3}\d{1,3}|\b[[:xdigit:]]{7,64}\b|(?:[A-Za-z]:[\\/]|/)[^\s<>"']+"#).unwrap();
            let mut seen = std::collections::HashSet::new();
            self.quick = self
                .pane()
                .all(false)
                .lines()
                .rev()
                .flat_map(|l| {
                    re.find_iter(l)
                        .map(|m| m.as_str().trim_end_matches([',', ';', ')']).to_owned())
                })
                .filter(|x| seen.insert(x.clone()))
                .take(300)
                .collect();
        }
    }
    fn restart(&mut self) {
        let p = Session::start(&self.ctx, self.pane().profile.clone(), &self.s);
        *self.current() = p;
    }
    /// The question was answered with yes.
    fn confirmed(&mut self, question: Question) {
        match question {
            Question::Close { whole } => self.close_now(whole),
            Question::CloseOthers => {
                for i in (0..self.tabs.len()).rev() {
                    if i != self.at && !self.tabs[i].pin {
                        self.close_tab(i)
                    }
                }
            }
            Question::Quit => self.quit(),
            Question::Restart => self.restart(),
            Question::Paste(t) => self.send_paste(&t),
            Question::Insert(t) => self.paste(t),
            Question::DeleteProfile(i) => {
                if self.s.custom.remove(i).name == self.s.default {
                    self.s.default.clear()
                }
            }
            Question::Reset => {
                let old = std::mem::take(&mut self.s);
                self.s.custom = old.custom;
                self.s.layouts = old.layouts;
                self.s.snippets = old.snippets;
                configure(&self.ctx, &self.s);
                self.top();
            }
        }
    }
    fn action(&mut self, a: &str) {
        self.overlay = None;
        match a {
            "New tab" => self.new_tab(self.default_profile()),
            "New window" => {
                if let Err(e) =
                    std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn())
                {
                    self.notice(e.to_string())
                }
            }
            "Duplicate tab" => {
                if let Some(layout) = self.tab().layout() {
                    self.open_layout(layout)
                } else {
                    self.notice("Choose a shell from New tab first.")
                }
            }
            "Reopen tab" => {
                if let Some(l) = self.closed.pop() {
                    self.open_layout(l)
                } else {
                    self.notice("No recently closed tabs")
                }
            }
            "Close pane" | "Close tab" => self.close(a == "Close tab", true),
            "Close other tabs" => self.question = Some(Question::CloseOthers),
            "Previous tab" | "Next tab" => {
                self.at = (self.at
                    + if a == "Next tab" {
                        1
                    } else {
                        self.tabs.len() - 1
                    })
                    % self.tabs.len()
            }
            "Move tab left" | "Move tab right" => {
                let n = (self.at
                    + if a.ends_with("left") {
                        self.tabs.len() - 1
                    } else {
                        1
                    })
                    % self.tabs.len();
                self.tabs.swap(self.at, n);
                self.at = n
            }
            "Pin tab" => self.tab_mut().pin = !self.tab().pin,
            "Cycle tab color" => self.tab_mut().color = (self.tab().color + 1) % 7,
            "Rename tab" => self.overlay(Overlay::Rename),
            "Save workspace" => self.overlay(Overlay::Workspace),
            "Split right" | "Split below" | "Restart shell" if self.pane().unavailable => {
                self.notice("Choose a shell from New tab first.")
            }
            "Split right" | "Split below" => {
                self.split(a == "Split right", self.pane().profile.clone())
            }
            "Next pane" | "Previous pane" => {
                let t = self.tab_mut();
                let n = t.panes.len();
                t.at = (t.at + if a == "Next pane" { 1 } else { n - 1 }) % n
            }
            "Zoom pane" => self.tab_mut().zoom = !self.tab().zoom,
            "Rotate split" => self.tab_mut().vertical = !self.tab().vertical,
            "Equalize panes" => self.tab_mut().ratio = 0.5,
            "Restart shell" => {
                if self.pane().running() {
                    self.question = Some(Question::Restart)
                } else {
                    self.restart()
                }
            }
            "Command palette" => self.overlay(Overlay::Commands),
            "Quick copy" => self.overlay(Overlay::Quick),
            "Settings" => {
                self.settings = !self.settings;
                self.focus = false;
                self.capture = None;
            }
            "Find" => self.overlay(Overlay::Find),
            "Copy selection" => {
                self.copy(self.pane().term.selection_to_string().unwrap_or_default())
            }
            "Copy screen" | "Copy history" => self.copy(self.pane().all(a == "Copy screen")),
            "Copy launch folder" => self.copy(
                if self.pane().profile.cwd.as_os_str().is_empty() {
                    std::env::home_dir().unwrap_or_default()
                } else {
                    self.pane().profile.cwd.clone()
                }
                .display()
                .to_string(),
            ),
            "Copy shell path" => self.copy(self.pane().profile.exe.display().to_string()),
            "Paste" => match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(t) => self.paste(t),
                Err(e) => self.notice(e.to_string()),
            },
            "Select all" => self.current().select_all(),
            "Clear history" => {
                let t = &mut self.current().term;
                t.selection = None;
                t.scroll_display(Scroll::Bottom);
                t.grid_mut().clear_history();
            }
            "Clear screen" => self.current().term.clear_screen(ClearMode::All),
            "Reset terminal" => self.current().term.reset_state(),
            "Send interrupt" => self.send("\x03".into()),
            "Send EOF" => self.send("\x04".into()),
            "Scroll to top" => self.current().term.scroll_display(Scroll::Top),
            "Scroll to bottom" => self.current().term.scroll_display(Scroll::Bottom),
            "Set bookmark" => {
                let t = &self.pane().term;
                self.current().mark =
                    Some((Line(-(t.grid().display_offset() as i32)), t.history_size()));
                self.notice("Top line bookmarked")
            }
            "Jump to bookmark" => {
                if let Some((line, h)) = self.pane().mark {
                    let t = &mut self.current().term;
                    let offset = (t.history_size() as i32 - h as i32 - line.0).max(0);
                    t.scroll_display(Scroll::Bottom);
                    t.scroll_display(Scroll::Delta(offset));
                }
            }
            "Save transcript" => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("terminal.txt")
                    .save_file()
                {
                    match wiz_base::save::replace(&path, self.pane().all(false).as_bytes()) {
                        Ok(()) => self.notice("Transcript saved"),
                        Err(e) => self.notice(e.to_string()),
                    }
                }
            }
            "Lock input" => self.current().locked = !self.pane().locked,
            "Focus mode" => self.focus = !self.focus,
            "Fullscreen" => {
                self.fullscreen = !self.fullscreen;
                self.ctx.send_viewport_cmd(VC::Fullscreen(self.fullscreen))
            }
            "Always on top" => {
                self.s.top = !self.s.top;
                self.top()
            }
            "Zoom in" => self.s.size = (self.s.size + 1.).min(42.),
            "Zoom out" => self.s.size = (self.s.size - 1.).max(9.),
            "Reset zoom" => self.s.size = 16.,
            "Toggle status bar" => self.s.status = !self.s.status,
            "Toggle bell" => self.s.bell = !self.s.bell,
            "Toggle clock" => self.s.clock = !self.s.clock,
            "Toggle scrollbar" => self.s.scrollbars = !self.s.scrollbars,
            "Toggle mouse reporting" => self.s.mouse = !self.s.mouse,
            "Refresh profiles" => self.discover(),
            _ => {}
        }
    }
}
fn configure(ctx: &egui::Context, s: &Settings) {
    if s.shell_theme {
        wiz_ui::configure_product(ctx, PRODUCT)
    } else {
        wiz_ui::configure_product_local(ctx, PRODUCT)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// A window whose only pane runs nothing and which saves nothing.
    fn app(ctx: &egui::Context) -> App {
        let s = Settings::default();
        let nothing = Session::start(ctx, Profile::default(), &s);
        assert!(!nothing.running());
        App {
            question: None,
            ctx: ctx.clone(),
            saved: s.clone(),
            s,
            can_save: false,
            changed: None,
            profiles: vec![],
            wsl: None,
            tabs: vec![Tab::new(nothing)],
            at: 0,
            closed: vec![],
            settings: false,
            pages: Default::default(),
            editor: None,
            capture: None,
            overlay: None,
            query: String::new(),
            focus_field: false,
            choice: 0,
            case: false,
            regex: false,
            word: false,
            find_error: String::new(),
            notices: Default::default(),
            focus: false,
            quitting: false,
            fullscreen: false,
            menu_open: false,
            quick: vec![],
            drag: None,
            font: PathBuf::new(),
        }
    }
    #[test]
    fn unavailable_launch_requests_never_fall_back_to_a_shell() {
        let mut a = app(&egui::Context::default());
        a.profiles.push(Profile {
            name: "Default".into(),
            exe: PathBuf::from("synthetic-executable"),
            ..Default::default()
        });
        assert_eq!(a.starting_profile(None, None).unwrap().name, "Default");
        let error = a.starting_profile(Some("Missing"), None).unwrap_err();
        let missing = Session::unavailable(&a.s, error);
        assert!(missing.pid().is_none() && !missing.running());
        assert!(
            missing
                .error
                .as_deref()
                .unwrap()
                .contains("--list-profiles")
        );
        assert!(a.starting_profile(Some(""), None).is_err());
        let temp = tempfile::tempdir().unwrap();
        assert!(
            a.starting_profile(None, Some(temp.path().join("missing")))
                .is_err()
        );
        let valid = a
            .starting_profile(Some("Default"), Some(temp.path().into()))
            .unwrap();
        assert_eq!(valid.cwd, temp.path().canonicalize().unwrap());
    }

    #[test]
    fn unavailable_panes_never_resolve_as_named_profiles_or_replace_workspaces() {
        let mut a = app(&egui::Context::default());
        // These synthetic profiles have no executable. Resolving the wrong one
        // is observable as an extra pane even though neither can run a process.
        for name in ["Launch failed", "Saved"] {
            a.s.custom.push(Profile {
                name: name.into(),
                ..Default::default()
            });
        }
        a.tabs[0] = Tab::new(Session::unavailable(&a.s, "Missing".into()));
        let previous = Layout {
            title: "Keep".into(),
            profiles: vec!["Saved".into()],
            vertical: true,
            ratio: 0.5,
        };
        a.s.layouts.push(("Work".into(), vec![previous.clone()]));
        a.save_workspace("Work".into());
        assert_eq!(a.s.layouts.len(), 1);
        assert!(a.s.layouts[0].1 == [previous]);
        for action in ["Duplicate tab", "Split right", "Restart shell"] {
            a.action(action);
            assert_eq!(a.tabs.len(), 1);
            assert!(a.tab().layout().is_none());
        }
        a.new_tab(a.s.custom[1].clone());
        a.tabs[1]
            .panes
            .push(Session::unavailable(&a.s, "Missing".into()));
        a.save_workspace("Work".into());
        assert_eq!(a.s.layouts[0].1.len(), 1);
        let saved = a.s.layouts[0].1[0].clone();
        assert_eq!(saved.profiles, ["Saved"]);
        a.close_tab(0);
        assert!(a.closed.is_empty());
        a.action("Reopen tab");
        assert_eq!(a.tabs.len(), 1);
        a.open_layout(saved);
        assert_eq!(a.tab().panes.len(), 1);
        assert_eq!(a.pane().profile.name, "Saved");
        assert!(!a.pane().running());
    }

    fn frame(app: &mut App, events: Vec<Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Default::default(),
                egui::vec2(1100., 700.),
            )),
            focused: true,
            events,
            ..Default::default()
        };
        let _ = app.ctx.clone().run_ui(input, |ui| {
            eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest())
        });
    }
    fn press(app: &mut App, key: Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                }],
            );
        }
    }

    #[test]
    fn a_question_starts_on_the_safe_answer() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.tabs[0].pin = true;
        app.tabs[0].name = "kept".into();
        app.close(true, true);
        assert!(matches!(
            app.question,
            Some(Question::Close { whole: true })
        ));
        for _ in 0..4 {
            frame(&mut app, vec![]);
        }
        press(&mut app, Key::Enter, Default::default());
        assert!(app.question.is_none() && !app.quitting);
        assert_eq!(app.tabs[0].name, "kept");

        app.close(true, true);
        let question = app.question.take().unwrap();
        app.confirmed(question);
        assert!(app.quitting);
    }

    #[test]
    fn overlays_and_the_exit_strip_draw() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        for o in [
            Overlay::Commands,
            Overlay::Quick,
            Overlay::Find,
            Overlay::Rename,
            Overlay::Workspace,
        ] {
            app.overlay(o);
            for _ in 0..4 {
                frame(&mut app, vec![]);
            }
            assert!(app.overlay == Some(o));
            press(&mut app, Key::Escape, Default::default());
            assert!(app.overlay.is_none());
        }
        app.overlay(Overlay::Rename);
        for _ in 0..4 {
            frame(&mut app, vec![]);
        }
        frame(&mut app, vec![Event::Text("work".into())]);
        press(&mut app, Key::Enter, Default::default());
        assert!(app.overlay.is_none());
        assert_eq!(app.tabs[0].name, "work");
    }
}
