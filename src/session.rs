use crate::config::{Profile, Settings};
use alacritty_terminal::{
    Term,
    event::{Event, EventListener, WindowSize},
    grid::{Dimensions, Scroll},
    index::{Boundary, Column, Direction, Line, Point, Side},
    selection::{Selection, SelectionType},
    term::{Config, Osc52, TermMode, search::RegexSearch, test::TermSize},
    vte::ansi::{Processor, Rgb},
};
use anyhow::{Context, Result};
use eframe::egui;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::sync::{Arc, Mutex};
use std::{
    cell::RefCell,
    collections::VecDeque,
    io::{Read, Write},
    rc::Rc,
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Instant,
};
use wiz_base::terminal::misleading;

#[derive(Default, Clone)]
pub struct Events(Rc<RefCell<VecDeque<Event>>>);
impl EventListener for Events {
    fn send_event(&self, event: Event) {
        self.0.borrow_mut().push_back(event)
    }
}
enum Packet {
    Bytes(Vec<u8>),
    End(u32),
    Error(String),
}
struct Process {
    master: Box<dyn MasterPty + Send>,
    child: Arc<Mutex<Box<dyn Child + Send + Sync>>>,
    tx: SyncSender<String>,
    rx: Receiver<Packet>,
    pid: Option<u32>,
}
impl Drop for Process {
    fn drop(&mut self) {
        // Never signal a PID that may have been reused after the shell was reaped.
        if let Ok(mut child) = self.child.lock()
            && matches!(child.try_wait(), Ok(None))
        {
            let _ = child.kill();
        }
    }
}
fn size(cols: usize, rows: usize) -> PtySize {
    PtySize {
        rows: rows as u16,
        cols: cols as u16,
        ..Default::default()
    }
}
impl Process {
    fn spawn(ctx: egui::Context, p: &Profile) -> Result<Self> {
        p.validate()?;
        let pair = native_pty_system().openpty(size(100, 30))?;
        let mut cmd = CommandBuilder::new(&p.exe);
        cmd.args(&p.args);
        if !p.cwd.as_os_str().is_empty() {
            cmd.cwd(&p.cwd)
        } else if let Some(home) = std::env::home_dir() {
            cmd.cwd(home)
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("TERM_PROGRAM", "TermWiz");
        for (k, v) in &p.vars {
            cmd.env(k, v)
        }
        let mut read = pair.master.try_clone_reader()?;
        let mut write = pair.master.take_writer()?;
        let child = pair
            .slave
            .spawn_command(cmd)
            .context("Could not start shell")?;
        drop(pair.slave);
        let pid = child.process_id();
        let child = Arc::new(Mutex::new(child));
        let watch = child.clone();
        let (output, rx) = mpsc::sync_channel(64);
        let (tx, input) = mpsc::sync_channel::<String>(256);
        let notify = ctx.clone();
        let err = output.clone();
        thread::spawn(move || {
            for text in input {
                if let Err(e) = write.write_all(text.as_bytes()).and_then(|_| write.flush()) {
                    let _ = err.send(Packet::Error(e.to_string()));
                    notify.request_repaint();
                    break;
                }
            }
        });
        let notify = ctx.clone();
        let stream = output.clone();
        thread::spawn(move || {
            let mut buf = [0; 16384];
            loop {
                match read.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if stream.send(Packet::Bytes(buf[..n].to_vec())).is_err() {
                            break;
                        }
                        notify.request_repaint();
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
        thread::spawn(move || {
            let end = loop {
                let result = watch.lock().unwrap().try_wait();
                match result {
                    Ok(Some(x)) => break Packet::End(x.exit_code()),
                    Ok(None) => thread::sleep(std::time::Duration::from_millis(80)),
                    Err(e) => break Packet::Error(e.to_string()),
                }
            };
            let _ = output.send(end);
            ctx.request_repaint();
        });
        Ok(Self {
            master: pair.master,
            child,
            tx,
            rx,
            pid,
        })
    }
}
pub struct Session {
    // A launch error with no resolved profile cannot identify a shell by name.
    pub unavailable: bool,
    pub profile: Profile,
    pub term: Term<Events>,
    parser: Processor,
    events: Events,
    process: Option<Process>,
    pub exit: Option<u32>,
    pub error: Option<String>,
    pub title: String,
    pub bell: Option<Instant>,
    pub unread: bool,
    pub locked: bool,
    pub started: Instant,
    pub last_input: Instant,
    pub last_mouse: Option<(usize, usize)>,
    pub scroll: f32,
    pub focused: bool,
    pub mark: Option<(Line, usize)>,
}
fn config(history: usize) -> Config {
    Config {
        scrolling_history: history,
        osc52: Osc52::Disabled,
        ..Default::default()
    }
}
impl Session {
    pub fn start(ctx: &egui::Context, p: Profile, s: &Settings) -> Self {
        let result = Process::spawn(ctx.clone(), &p);
        Self::pane(Some(p), s, result)
    }

    pub fn unavailable(s: &Settings, message: String) -> Self {
        Self::pane(None, s, Err(anyhow::anyhow!(message)))
    }

    fn pane(profile: Option<Profile>, s: &Settings, result: Result<Process>) -> Self {
        let unavailable = profile.is_none();
        let p = profile.unwrap_or_else(|| Profile {
            name: "Launch failed".into(),
            ..Default::default()
        });
        let events = Events::default();
        let term = Term::new(config(s.history), &TermSize::new(100, 30), events.clone());
        let (process, error) = match result {
            Ok(proc) => (Some(proc), None),
            Err(e) => (None, Some(format!("{e:#}"))),
        };
        Self {
            unavailable,
            profile: p,
            term,
            parser: Processor::new(),
            events,
            process,
            error,
            exit: None,
            title: String::new(),
            bell: None,
            unread: false,
            locked: false,
            started: Instant::now(),
            last_input: Instant::now(),
            last_mouse: None,
            scroll: 0.,
            focused: false,
            mark: None,
        }
    }
    pub fn running(&self) -> bool {
        self.process.is_some() && self.exit.is_none()
    }
    pub fn pid(&self) -> Option<u32> {
        self.process.as_ref()?.pid
    }
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if (cols, rows) == (self.term.columns(), self.term.screen_lines()) {
            return;
        }
        if let Some(p) = &self.process
            && let Err(e) = p.master.resize(size(cols, rows))
        {
            self.error = Some(e.to_string());
        }
        self.term.resize(TermSize::new(cols, rows));
    }
    pub fn set_history(&mut self, h: usize) {
        self.term.set_options(config(h))
    }
    fn send(&mut self, text: String) {
        if let Some(p) = &self.process
            && self.running()
            && p.tx.try_send(text).is_err()
        {
            self.error =
                Some("The shell input queue is full or closed. Check the last input.".into())
        }
    }
    pub fn input(&mut self, text: String, follow: bool) {
        if self.locked || text.is_empty() {
            return;
        }
        self.last_input = Instant::now();
        self.term.selection = None;
        if follow {
            self.term.scroll_display(Scroll::Bottom)
        }
        self.send(text)
    }
    pub fn focus(&mut self, yes: bool) {
        if self.focused != yes {
            self.focused = yes;
            if self.term.mode().contains(TermMode::FOCUS_IN_OUT) {
                self.send(if yes { "\x1b[I" } else { "\x1b[O" }.into())
            }
        }
    }
    pub fn poll(&mut self, ctx: &egui::Context, s: &Settings) {
        for i in 0..16 {
            let Some(packet) = self.process.as_ref().and_then(|p| p.rx.try_recv().ok()) else {
                break;
            };
            match packet {
                Packet::Bytes(bytes) => {
                    self.parser.advance(&mut self.term, &bytes);
                    self.unread |= !self.focused;
                }
                Packet::End(code) => self.exit = Some(code),
                Packet::Error(e) => self.error = Some(e),
            }
            if i == 15 {
                ctx.request_repaint();
            }
            while let Some(event) = {
                let mut q = self.events.0.borrow_mut();
                q.pop_front()
            } {
                match event {
                    Event::Title(t) => {
                        self.title = t.chars().filter(|&c| !misleading(c)).take(80).collect()
                    }
                    Event::ResetTitle => self.title.clear(),
                    Event::PtyWrite(text) => self.send(text),
                    Event::Bell if s.bell => self.bell = Some(Instant::now()),
                    Event::ColorRequest(i, f) => {
                        let [r, g, b] = crate::paint::indexed(s, i);
                        self.send(f(Rgb { r, g, b }));
                    }
                    Event::TextAreaSizeRequest(f) => self.send(f(WindowSize {
                        num_lines: self.term.screen_lines() as u16,
                        num_cols: self.term.columns() as u16,
                        cell_width: 0,
                        cell_height: 0,
                    })),
                    _ => {}
                }
            }
        }
        if self.focused {
            self.unread = false
        }
    }
    pub fn all(&self, visible: bool) -> String {
        let top = if visible {
            Line(-(self.term.grid().display_offset() as i32))
        } else {
            self.term.topmost_line()
        };
        let end = if visible {
            Line(top.0 + self.term.screen_lines() as i32 - 1)
        } else {
            self.term.bottommost_line()
        };
        self.term
            .bounds_to_string(
                Point::new(top, Column(0)),
                Point::new(end, self.term.last_column()),
            )
            .trim_end()
            .to_string()
    }
    pub fn select_all(&mut self) {
        let mut sel = Selection::new(
            SelectionType::Simple,
            Point::new(self.term.topmost_line(), Column(0)),
            Side::Left,
        );
        sel.update(
            Point::new(self.term.bottommost_line(), self.term.last_column()),
            Side::Right,
        );
        self.term.selection = Some(sel);
    }
    pub fn find(&mut self, pattern: &str, back: bool) -> Result<bool> {
        let mut re = RegexSearch::new(pattern).map_err(|e| anyhow::anyhow!("{e}"))?;
        let t = &mut self.term;
        let origin = if let Some(sel) = t.selection.as_ref().and_then(|s| s.to_range(t)) {
            if back {
                sel.start.sub(t, Boundary::None, 1)
            } else {
                sel.end.add(t, Boundary::None, 1)
            }
        } else if back {
            Point::new(t.bottommost_line(), t.last_column())
        } else {
            Point::new(t.topmost_line(), Column(0))
        };
        let dir = if back {
            Direction::Left
        } else {
            Direction::Right
        };
        if let Some(hit) = t.search_next(
            &mut re,
            origin,
            dir,
            if back { Side::Right } else { Side::Left },
            None,
        ) {
            t.scroll_to_point(*hit.start());
            let mut sel = Selection::new(SelectionType::Simple, *hit.start(), Side::Left);
            sel.update(*hit.end(), Side::Right);
            t.selection = Some(sel);
            return Ok(true);
        }
        Ok(false)
    }
}
pub fn paste_text(text: &str, bracketed: bool) -> String {
    let clean = text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect::<String>();
    if bracketed {
        format!("\x1b[200~{clean}\x1b[201~")
    } else {
        clean.replace('\n', "\r")
    }
}
pub fn risky(text: &str) -> bool {
    text.len() > 512 || text.contains(misleading)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sanitize() {
        assert!(risky("echo 1\n"));
        assert!(risky("\x1b[201~"));
        assert!(risky("echo \u{200f}1"));
        assert!(!risky("cargo test"));
        assert_eq!(
            paste_text("a\r\nb\x1b[201~\x07", true),
            "\x1b[200~a\nb[201~\x1b[201~"
        );
        assert_eq!(paste_text("a\nb", false), "a\rb")
    }
    #[test]
    fn emulator() {
        let mut p = Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new();
        let events = Events::default();
        let mut t = Term::new(config(10), &TermSize::new(20, 4), events.clone());
        p.advance(
            &mut t,
            b"\x1b[31mred\x1b[0m\x1b]52;c;dGVzdA==\x07\x1b[?2004h",
        );
        assert!(t.mode().contains(TermMode::BRACKETED_PASTE));
        assert!(
            events
                .0
                .borrow()
                .iter()
                .all(|e| !matches!(e, Event::ClipboardStore(..) | Event::ClipboardLoad(..)))
        );
        p.advance(&mut t, b"\x1b[?1049hother\x1b[?1049l");
        assert_eq!(t.grid()[Line(0)][Column(0)].c, 'r');
    }
    #[test]
    fn real_pty() {
        let ctx = egui::Context::default();
        let settings = Settings::default();
        let mut profile = crate::config::discover()
            .into_iter()
            .find(|p| {
                p.name
                    == if cfg!(windows) {
                        "Command Prompt"
                    } else {
                        "sh"
                    }
            })
            .unwrap();
        profile.vars.push(("TW_ID".into(), "794".into()));
        if cfg!(windows) {
            profile.args = vec!["/D".into(), "/Q".into()]
        }
        let mut pane = Session::start(&ctx, profile, &settings);
        assert!(pane.running(), "{:?}", pane.error);
        pane.resize(89, 20);
        pane.input(
            if cfg!(windows) {
                "echo TW_TEST_%TW_ID%\r"
            } else {
                "echo TW_TEST_$TW_ID\r"
            }
            .into(),
            true,
        );
        let start = Instant::now();
        loop {
            pane.poll(&ctx, &settings);
            if pane.all(false).contains("TW_TEST_794") {
                break;
            }
            assert!(
                start.elapsed().as_secs() < 15,
                "{:?} {}",
                pane.error,
                pane.all(false)
            );
            thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(pane.find("TW_TEST_[0-9]+", true).unwrap());
        assert_eq!(pane.term.selection_to_string().unwrap(), "TW_TEST_794");
        assert!(!pane.find("NO_SUCH_OUTPUT", false).unwrap());
        assert_eq!(pane.term.columns(), 89);
        assert_eq!(pane.term.screen_lines(), 20);
        pane.input("exit 7\r".into(), true);
        while pane.exit.is_none() {
            pane.poll(&ctx, &settings);
            assert!(start.elapsed().as_secs() < 20);
            thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(pane.exit, Some(7));
    }
    #[test]
    fn alternate_shell() {
        let mut profile = crate::config::discover()
            .into_iter()
            .find(|p| {
                p.name
                    == if cfg!(windows) {
                        "Windows PowerShell"
                    } else {
                        "bash"
                    }
            })
            .unwrap();
        profile.args = if cfg!(windows) {
            vec![
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Write-Output (20+22)",
            ]
        } else {
            vec!["--noprofile", "--norc", "-c", "echo $((20+22))"]
        }
        .into_iter()
        .map(String::from)
        .collect();
        let ctx = egui::Context::default();
        let settings = Settings::default();
        let mut pane = Session::start(&ctx, profile, &settings);
        let start = Instant::now();
        while pane.exit.is_none() || !pane.all(false).contains("42") {
            pane.poll(&ctx, &settings);
            assert!(
                start.elapsed().as_secs() < 25,
                "{:?} {}",
                pane.error,
                pane.all(false)
            );
            thread::sleep(std::time::Duration::from_millis(30));
        }
        assert_eq!(pane.exit, Some(0));
    }
}
