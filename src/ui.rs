use super::*;
use crate::paint::col;
use egui::{Align, Frame, Layout as Flow, Margin, Rect, RichText, Ui, pos2, vec2};
use input::ACTIONS;
use wiz_ui::{Button, Header, Icon};
fn short(text: &str, n: usize) -> String {
    if text.chars().count() > n {
        format!("{}…", text.chars().take(n).collect::<String>())
    } else {
        text.into()
    }
}
impl App {
    fn keys(&mut self) {
        let events = self.ctx.input(|i| i.events.clone());
        if self.settings {
            if let Some(name) = self.capture.clone() {
                for e in events {
                    if let Event::Key {
                        key, pressed: true, ..
                    } = e
                    {
                        self.capture = None;
                        if key != Key::Escape {
                            let k = key.name();
                            if ACTIONS
                                .iter()
                                .any(|(a, d)| *a != name && input::binding(&self.s, a, d) == k)
                                || matches!(key, Key::C | Key::V | Key::X)
                            {
                                self.notice("Shortcut already used or reserved for the clipboard")
                            } else {
                                self.s.keys.retain(|(n, _)| n != &name);
                                self.s.keys.push((name, k.into()))
                            }
                        }
                        break;
                    }
                }
            } else if self.ctx.input(|i| i.key_pressed(Key::Escape)) {
                if self.editor.is_some() {
                    self.editor = None
                } else {
                    self.settings = false
                }
            }
            return;
        }
        if self.menu_open {
            return;
        }
        if self.overlay.is_some() {
            if self.ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.overlay = None
            }
            return;
        }
        for event in events {
            match event {
                Event::Key {
                    key,
                    pressed: true,
                    modifiers: m,
                    ..
                } => {
                    if m.command
                        && m.shift
                        && let Some((name, _)) = ACTIONS
                            .iter()
                            .find(|(a, d)| input::binding(&self.s, a, d) == key.name())
                    {
                        self.action(name);
                        return;
                    }
                    if m.command {
                        match key {
                            Key::Comma => {
                                self.action("Settings");
                                return;
                            }
                            Key::Tab => {
                                self.action(if m.shift { "Previous tab" } else { "Next tab" });
                                return;
                            }
                            Key::Plus | Key::Equals => {
                                self.action("Zoom in");
                                return;
                            }
                            Key::Minus => {
                                self.action("Zoom out");
                                return;
                            }
                            Key::Num0 => {
                                self.action("Reset zoom");
                                return;
                            }
                            Key::Num1
                            | Key::Num2
                            | Key::Num3
                            | Key::Num4
                            | Key::Num5
                            | Key::Num6
                            | Key::Num7
                            | Key::Num8
                            | Key::Num9 => {
                                let i = key.name().chars().last().unwrap().to_digit(10).unwrap()
                                    as usize;
                                if i <= self.tabs.len() {
                                    self.at = i - 1
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                    if key == Key::F11 && !m.shift {
                        self.action("Fullscreen");
                        return;
                    }
                    if self.focus && key == Key::Escape {
                        self.focus = false;
                        return;
                    }
                    if m.shift && matches!(key, Key::PageUp | Key::PageDown | Key::Home | Key::End)
                    {
                        self.current().term.scroll_display(match key {
                            Key::PageUp => Scroll::PageUp,
                            Key::PageDown => Scroll::PageDown,
                            Key::Home => Scroll::Top,
                            _ => Scroll::Bottom,
                        });
                        return;
                    }
                    if let Some(text) = input::key(key, m, *self.pane().term.mode()) {
                        self.send(text)
                    }
                }
                Event::Text(t) | Event::Ime(egui::ImeEvent::Commit(t)) => {
                    let alt = self.ctx.input(|i| i.modifiers.alt && !i.modifiers.ctrl);
                    self.send(if alt { format!("\x1b{t}") } else { t });
                }
                Event::Copy => {
                    if self.pane().term.selection_to_string().is_some()
                        || self.ctx.input(|i| i.modifiers.shift || i.modifiers.mac_cmd)
                    {
                        self.action("Copy selection")
                    } else {
                        self.send("\x03".into())
                    }
                }
                Event::Cut => self.send("\x18".into()),
                Event::Paste(t) => self.paste(t),
                _ => {}
            }
        }
        if self.ctx.input(|i| i.modifiers.ctrl && i.zoom_delta() != 1.) {
            self.action(if self.ctx.input(|i| i.zoom_delta() > 1.) {
                "Zoom in"
            } else {
                "Zoom out"
            })
        }
        let paths = self.ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect::<Vec<_>>()
        });
        if !paths.is_empty() {
            let cmd = self.pane().profile.name == "Command Prompt";
            let quoted = paths
                .iter()
                .map(|p| {
                    let v = p.display().to_string();
                    if cmd {
                        format!("\"{v}\"")
                    } else if cfg!(windows) {
                        format!("'{}'", v.replace('\'', "''"))
                    } else {
                        format!("'{}'", v.replace('\'', "'\\''"))
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            if ask(
                "Insert file paths?",
                &format!("Check quoting for this shell before pressing Enter.\n\n{quoted}"),
            ) {
                self.paste(quoted)
            }
        }
    }
    fn header(&mut self, ui: &mut Ui) {
        let mut action = None;
        let mut launch = None;
        let mut snippet = None;
        let logo = self.logo.clone();
        Header::for_app("TermWiz", Some(&logo))
            .window()
            .show_inside(ui, |bar| {
                bar.leading(|ui| {
                    if self.settings {
                        if ui.add(Button::quiet(Icon::Back, "Terminal")).clicked() {
                            action = Some("Settings")
                        }
                    } else {
                        ui.spacing_mut().item_spacing.x = 3.;
                        if ui.add(Button::primary(Icon::Plus, "New tab")).clicked() {
                            action = Some("New tab")
                        }
                        wiz_ui::button::menu(
                            ui,
                            Button::icon(Icon::Code, "Shell profiles"),
                            |ui| {
                                ui.set_min_width(245.);
                                ui.label(
                                    RichText::new("PROFILES")
                                        .small()
                                        .color(wiz_ui::palette(ui.ctx()).muted),
                                );
                                egui::ScrollArea::vertical()
                                    .max_height(380.)
                                    .show(ui, |ui| {
                                        for p in self.profiles() {
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .add(Button::quiet(Icon::Code, &p.name))
                                                    .on_hover_text(p.exe.display().to_string())
                                                    .clicked()
                                                {
                                                    launch = Some((p.clone(), false));
                                                    ui.close()
                                                }
                                                ui.with_layout(
                                                    Flow::right_to_left(Align::Center),
                                                    |ui| {
                                                        if ui
                                                            .add(Button::icon(
                                                                Icon::Grid,
                                                                "Split with this profile",
                                                            ))
                                                            .clicked()
                                                        {
                                                            launch = Some((p.clone(), true));
                                                            ui.close()
                                                        }
                                                    },
                                                );
                                            });
                                        }
                                    });
                                ui.separator();
                                if ui
                                    .add(Button::quiet(Icon::Settings, "Manage profiles"))
                                    .clicked()
                                {
                                    self.pages.select("profiles");
                                    action = Some("Settings");
                                    ui.close()
                                }
                            },
                        );
                        if ui.available_width() > 370. {
                            wiz_ui::button::menu(
                                ui,
                                Button::quiet(Icon::Grid, "Split").menu_indicator(),
                                |ui| {
                                    for a in [
                                        "Split right",
                                        "Split below",
                                        "Rotate split",
                                        "Equalize panes",
                                        "Zoom pane",
                                        "Next pane",
                                        "Close pane",
                                    ] {
                                        if ui.button(a).clicked() {
                                            action = Some(a);
                                            ui.close()
                                        }
                                    }
                                },
                            );
                        }
                    }
                });
                bar.trailing(|ui| {
                    if ui
                        .add(
                            Button::tab(self.settings, Icon::Settings, "Settings  Ctrl+,")
                                .icon_only(),
                        )
                        .clicked()
                    {
                        action = Some("Settings")
                    }
                    if !self.settings {
                        if ui
                            .add(Button::icon(Icon::Search, "Find  Ctrl+Shift+F"))
                            .clicked()
                        {
                            action = Some("Find")
                        }
                        wiz_ui::button::menu(ui, Button::icon(Icon::Clipboard, "Snippets"), |ui| {
                            if self.s.snippets.is_empty() {
                                ui.label("Save text in Settings → Snippets.");
                            }
                            for (name, t) in &self.s.snippets {
                                if ui.button(name).clicked() {
                                    snippet = Some(t.clone());
                                    ui.close()
                                }
                            }
                        });
                        if ui
                            .add(if ui.available_width() < 275. {
                                Button::icon(Icon::Keyboard, "Commands")
                            } else {
                                Button::quiet(Icon::Keyboard, "Commands")
                            })
                            .on_hover_text("Command palette  Ctrl+Shift+P")
                            .clicked()
                        {
                            action = Some("Command palette")
                        }
                    }
                });
            });
        if let Some(a) = action {
            self.action(a)
        }
        if let Some((p, split)) = launch {
            if split {
                self.split(true, p)
            } else {
                self.new_tab(p)
            }
        }
        if let Some(t) = snippet {
            self.paste(t)
        }
    }
    fn strip(&mut self, ui: &mut Ui) {
        let palette = wiz_ui::palette(ui.ctx());
        let mut click = None;
        let mut action = None;
        let mut drop_at = None;
        egui::Panel::top("tabs")
            .exact_size(42.)
            .frame(
                Frame::new()
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show_inside(ui, |ui| {
                egui::ScrollArea::horizontal()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.;
                            for (i, t) in self.tabs.iter().enumerate() {
                                let active = i == self.at;
                                let p = t.pane();
                                let accent = if t.color == 0 {
                                    col(p.profile.tint.unwrap_or(self.s.colors[2]))
                                } else {
                                    col(self.s.colors[t.color + 4])
                                };
                                let title = short(&t.title(&self.s), 22);
                                let label = format!(
                                    "{}{}{}",
                                    if t.pin {
                                        "◆  "
                                    } else if t.panes.iter().any(|p| p.unread) {
                                        "●  "
                                    } else {
                                        ""
                                    },
                                    title,
                                    if t.panes.len() > 1 {
                                        format!("  ·  {}", t.panes.len())
                                    } else {
                                        String::new()
                                    }
                                );
                                let width =
                                    (ui.fonts_mut(|f| {
                                        f.layout_no_wrap(
                                            label.clone(),
                                            egui::FontId::proportional(14.),
                                            palette.text,
                                        )
                                    })
                                    .size()
                                    .x + 68.)
                                        .max(138.);
                                let (r, res) = ui.allocate_exact_size(
                                    vec2(width, 34.),
                                    egui::Sense::click_and_drag(),
                                );
                                if active || res.hovered() {
                                    ui.painter().rect_filled(
                                        r,
                                        6,
                                        if active { palette.surface } else { palette.bg },
                                    );
                                }
                                if active {
                                    ui.painter().hline(
                                        r.x_range().shrink(8.),
                                        r.bottom() - 1.,
                                        (2., accent),
                                    );
                                }
                                ui.painter().circle_filled(
                                    r.left_center() + vec2(13., 0.),
                                    3.5,
                                    if p.running() {
                                        accent
                                    } else {
                                        egui::Color32::GRAY
                                    },
                                );
                                ui.painter().text(
                                    r.left_center() + vec2(24., 0.),
                                    egui::Align2::LEFT_CENTER,
                                    label,
                                    egui::FontId::proportional(14.),
                                    if active { palette.text } else { palette.muted },
                                );
                                let close = ui.interact(
                                    Rect::from_center_size(
                                        r.right_center() - vec2(15., 0.),
                                        vec2(24., 26.),
                                    ),
                                    ui.id().with(("close", i)),
                                    egui::Sense::click(),
                                );
                                ui.painter().text(
                                    close.rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "×",
                                    egui::FontId::proportional(17.),
                                    if close.hovered() {
                                        palette.text
                                    } else {
                                        palette.muted
                                    },
                                );
                                if close.clicked() || res.middle_clicked() {
                                    click = Some(i);
                                    action = Some("Close tab")
                                } else if res.double_clicked() {
                                    click = Some(i);
                                    action = Some("Rename tab")
                                } else if res.clicked() {
                                    click = Some(i)
                                }
                                if res.drag_started() {
                                    self.drag = Some(i)
                                }
                                if res.contains_pointer() && ui.input(|i| i.pointer.any_released())
                                {
                                    drop_at = Some(i)
                                }
                                res.context_menu(|ui| {
                                    for a in [
                                        "Rename tab",
                                        "Duplicate tab",
                                        "Pin tab",
                                        "Cycle tab color",
                                        "Move tab left",
                                        "Move tab right",
                                        "Close other tabs",
                                        "Close tab",
                                    ] {
                                        if ui.button(a).clicked() {
                                            click = Some(i);
                                            action = Some(a);
                                            ui.close()
                                        }
                                    }
                                });
                                res.on_hover_text(format!(
                                    "{}\n{}",
                                    p.profile.name,
                                    p.profile.exe.display()
                                ));
                                if active
                                    && self.ctx.data_mut(|d| {
                                        d.get_temp::<usize>(egui::Id::new("prev-tab")) != Some(i)
                                    })
                                {
                                    ui.scroll_to_rect(r, None);
                                }
                            }
                            self.ctx
                                .data_mut(|d| d.insert_temp(egui::Id::new("prev-tab"), self.at));
                        });
                    });
            });
        if ui.input(|i| i.pointer.any_released())
            && let (Some(a), Some(b)) = (self.drag.take(), drop_at)
            && a != b
            && a < self.tabs.len()
        {
            self.tabs.swap(a, b);
            click = Some(b)
        }
        if let Some(i) = click {
            self.at = i
        }
        if let Some(a) = action {
            self.action(a)
        }
    }
    fn status(&self, ui: &mut Ui) {
        let palette = wiz_ui::palette(ui.ctx());
        let p = self.pane();
        let accent = palette.accent;
        egui::Panel::bottom("status")
            .exact_size(29.)
            .frame(
                Frame::new()
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show_inside(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.;
                    ui.label(
                        RichText::new(short(&p.profile.name, 25))
                            .size(12.)
                            .color(accent),
                    );
                    if self.s.pid
                        && let Some(pid) = p.pid()
                    {
                        ui.label(
                            RichText::new(format!("PID {pid}"))
                                .size(12.)
                                .color(palette.muted),
                        );
                    }
                    ui.label(
                        RichText::new(format!("{} × {}", p.term.columns(), p.term.screen_lines()))
                            .size(12.)
                            .color(palette.muted),
                    );
                    if p.term.grid().display_offset() > 0 {
                        ui.small(format!("↑ {} lines", p.term.grid().display_offset()));
                    }
                    if p.locked {
                        ui.colored_label(accent, "Input locked");
                    }
                    ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                        if self.s.clock {
                            ui.small(jiff::Zoned::now().strftime("%H:%M:%S").to_string());
                        }
                        let secs = p.started.elapsed().as_secs();
                        ui.small(format!(
                            "{:02}:{:02}:{:02}",
                            secs / 3600,
                            secs / 60 % 60,
                            secs % 60
                        ));
                        ui.small(format!("{} pt", self.s.size));
                        if ui.available_width() > 220. {
                            ui.label(
                                RichText::new("Ctrl+Shift+P   Commands")
                                    .size(12.)
                                    .color(palette.muted),
                            );
                        }
                    });
                });
            });
    }
    fn workspace(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        let t = &mut self.tabs[self.at];
        let n = t.panes.len();
        let mut action = None;
        let mut focus = None;
        let accent = wiz_ui::palette(ui.ctx()).accent;
        let mut rects = vec![(t.at, rect)];
        if n > 1 && !t.zoom {
            let (r1, r2, bar) = split(rect, t.vertical, t.ratio);
            let res = ui
                .interact(bar, ui.id().with("bar"), egui::Sense::drag())
                .on_hover_cursor(if t.vertical {
                    egui::CursorIcon::ResizeHorizontal
                } else {
                    egui::CursorIcon::ResizeVertical
                });
            if res.dragged()
                && let Some(pos) = res.interact_pointer_pos()
            {
                let frac = (pos - rect.min) / rect.size();
                t.ratio = if t.vertical { frac.x } else { frac.y }.clamp(0.2, 0.8);
            }
            ui.painter().rect_filled(
                bar,
                0,
                if res.hovered() {
                    accent
                } else {
                    wiz_ui::palette(ui.ctx()).line
                },
            );
            rects.clear();
            for (i, r) in [r1, r2].into_iter().enumerate() {
                if i + 2 < n {
                    let (a, b, _) = split(r, !t.vertical, 0.5);
                    rects.push((i, a));
                    rects.push((i + 2, b));
                } else {
                    rects.push((i, r))
                }
            }
        }
        for (i, rect) in rects {
            let p = &mut t.panes[i];
            let active = t.at == i;
            let mut area = rect;
            if n > 1 {
                area.min.y += 27.;
                let top = Rect::from_min_max(rect.min, pos2(rect.right(), area.top()));
                let palette = wiz_ui::palette(ui.ctx());
                ui.painter().rect_filled(
                    top,
                    0,
                    if active {
                        palette.surface
                    } else {
                        palette.panel
                    },
                );
                let label = format!("{}   {}", i + 1, short(&p.profile.name, 22));
                ui.painter().with_clip_rect(top).text(
                    top.left_center() + vec2(12., 0.),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(12.),
                    if active { accent } else { palette.muted },
                );
                let r = ui.interact(top, ui.id().with(("caption", i)), egui::Sense::click());
                if r.clicked() || r.double_clicked() {
                    focus = Some(i);
                    if r.double_clicked() {
                        action = Some("Zoom pane".into())
                    }
                }
            }
            ui.scope_builder(
                egui::UiBuilder::new().id_salt(("pane", i)).max_rect(area),
                |ui| {
                    if p.draw(ui, area, &self.s, active, &mut action) {
                        focus = Some(i)
                    }
                },
            );
            if active && n > 1 {
                ui.painter()
                    .rect_stroke(rect, 0, (1., accent), egui::StrokeKind::Inside);
            }
        }
        if let Some(i) = focus {
            t.at = i;
        }
        if let Some(a) = action {
            self.action(&a)
        }
    }
}
fn split(r: Rect, vertical: bool, f: f32) -> (Rect, Rect, Rect) {
    let (mut a, mut b, mut bar) = (r, r, r);
    if vertical {
        let x = r.left() + r.width() * f;
        a.max.x = x - 2.;
        b.min.x = x + 2.;
        bar.min.x = a.max.x;
        bar.max.x = b.min.x;
    } else {
        let y = r.top() + r.height() * f;
        a.max.y = y - 2.;
        b.min.y = y + 2.;
        bar.min.y = a.max.y;
        bar.max.y = b.min.y;
    }
    (a, b, bar)
}
impl App {
    fn popup(&mut self, ui: &mut Ui, o: Overlay) {
        let mut run = None;
        let mut commit = false;
        let mut back = false;
        let mut choices = vec![];
        let title = match o {
            Overlay::Commands => "Commands",
            Overlay::Rename => "Rename tab",
            Overlay::Workspace => "Save workspace",
            Overlay::Quick => "Quick copy",
            Overlay::Find => "Find in scrollback",
        };
        let palette = wiz_ui::palette(ui.ctx());
        let keys = ui.input(|i| {
            (
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.modifiers.shift,
            )
        });
        egui::Modal::new(egui::Id::new("prompt")).show(ui.ctx(), |ui| {
            ui.set_width(510.);
            ui.horizontal(|ui| {
                ui.heading(title);
                ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    if ui.add(Button::icon(Icon::Close, "Close")).clicked() {
                        self.overlay = None
                    }
                });
            });
            let res = ui.add(
                wiz_ui::text_edit(ui, &mut self.query)
                    .desired_width(f32::INFINITY)
                    .hint_text(match o {
                        Overlay::Commands => "Search commands, profiles and tabs",
                        Overlay::Quick => "Filter URLs, addresses, hashes and paths",
                        Overlay::Find => "Text or regular expression",
                        _ => "Name",
                    }),
            );
            if self.focus_field || keys.0 {
                res.request_focus();
                self.focus_field = false
            }
            if res.changed() {
                self.choice = 0;
                self.find_error.clear()
            }
            commit |= keys.0;
            match o {
                Overlay::Commands | Overlay::Quick => {
                    if o == Overlay::Commands {
                        for (name, k) in ACTIONS {
                            let key = input::binding(&self.s, name, k);
                            choices.push((
                                name.to_string(),
                                if key.is_empty() {
                                    String::new()
                                } else {
                                    format!("Ctrl+Shift+{key}")
                                },
                            ));
                        }
                        for (i, p) in self.profiles().enumerate() {
                            choices
                                .push((format!("Open · {}", p.name), format!("Profile {}", i + 1)))
                        }
                        for (i, t) in self.tabs.iter().enumerate() {
                            choices.push((
                                format!("Go to · {}", t.title(&self.s)),
                                format!("Tab {}", i + 1),
                            ))
                        }
                        for (i, (name, _)) in self.s.layouts.iter().enumerate() {
                            choices.push((
                                format!("Open workspace · {name}"),
                                format!("Workspace {}", i + 1),
                            ))
                        }
                        for (i, (name, _)) in self.s.snippets.iter().enumerate() {
                            choices.push((format!("Insert · {name}"), format!("Snippet {}", i + 1)))
                        }
                    } else {
                        choices.extend(self.quick.iter().map(|t| (t.clone(), String::new())))
                    }
                    let q = self.query.to_lowercase();
                    choices.retain(|(n, _)| {
                        q.split_whitespace().all(|w| n.to_lowercase().contains(w))
                    });
                    if choices.is_empty() {
                        ui.label("No matches");
                        return;
                    }
                    let len = choices.len();
                    self.choice = self.choice.min(len - 1);
                    if keys.1 {
                        self.choice = (self.choice + 1) % len
                    }
                    if keys.2 {
                        self.choice = (self.choice + len - 1) % len
                    }
                    egui::ScrollArea::vertical()
                        .max_height(280.)
                        .show(ui, |ui| {
                            for (i, (n, k)) in choices.iter().enumerate() {
                                let (r, res) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 31.),
                                    egui::Sense::click(),
                                );
                                if i == self.choice || res.hovered() {
                                    ui.painter().rect_filled(r, 5, palette.surface);
                                }
                                if i == self.choice && (keys.1 || keys.2 || res.changed()) {
                                    res.scroll_to_me(None);
                                }
                                ui.painter().with_clip_rect(r).text(
                                    r.left_center() + vec2(8., 0.),
                                    egui::Align2::LEFT_CENTER,
                                    short(n, 46),
                                    egui::FontId::proportional(14.),
                                    palette.text,
                                );
                                ui.painter().text(
                                    r.right_center() - vec2(8., 0.),
                                    egui::Align2::RIGHT_CENTER,
                                    k,
                                    egui::FontId::proportional(12.),
                                    palette.accent,
                                );
                                if res.clicked() {
                                    self.choice = i;
                                    commit = true
                                }
                            }
                        });
                    if commit {
                        run = Some(choices[self.choice].clone())
                    }
                }
                Overlay::Find => {
                    ui.horizontal(|ui| {
                        wiz_ui::checkbox(ui, &mut self.case, "Match case");
                        wiz_ui::checkbox(ui, &mut self.word, "Word");
                        wiz_ui::checkbox(ui, &mut self.regex, "Regex");
                        back = keys.3 || ui.add(Button::icon(Icon::Back, "Previous")).clicked();
                        commit |= back || ui.add(Button::primary(Icon::Forward, "Next")).clicked();
                    });
                    ui.label(&self.find_error);
                }
                _ => {
                    if o == Overlay::Workspace {
                        ui.label("Saves tab names and profile layouts. Sessions start fresh.");
                    }
                    commit |= ui.add(Button::primary(Icon::Check, "Save")).clicked();
                }
            }
        });
        if !commit {
            return;
        }
        match o {
            Overlay::Find => {
                if self.query.is_empty() {
                    return;
                }
                let mut pat = if self.regex {
                    self.query.clone()
                } else {
                    regex::escape(&self.query)
                };
                if self.word {
                    pat = format!(r"\b(?:{pat})\b")
                }
                if !self.case {
                    pat = format!("(?i){pat}")
                }
                self.find_error = match self.current().find(&pat, back) {
                    Ok(true) => "Match selected. Esc returns to the shell.".into(),
                    Ok(false) => "No match".into(),
                    Err(e) => short(&e.to_string(), 100),
                };
                self.focus_field = true;
            }
            Overlay::Rename => {
                self.tab_mut().name = self.query.trim().to_owned();
                self.overlay = None;
            }
            Overlay::Workspace => {
                if !self.query.trim().is_empty() {
                    let name = self.query.trim().to_owned();
                    self.s.layouts.retain(|(n, _)| *n != name);
                    self.s
                        .layouts
                        .push((name, self.tabs.iter().map(Tab::layout).collect()));
                    self.overlay = None;
                    self.notice("Workspace saved");
                }
            }
            _ => {
                if let Some((name, k)) = run {
                    self.overlay = None;
                    if o == Overlay::Quick {
                        self.copy(name)
                    } else if let Some((kind, id)) = k.split_once(' ')
                        && let Ok(i) = id.parse::<usize>()
                    {
                        let i = i - 1;
                        match kind {
                            "Profile" => {
                                let p = self.profiles().nth(i).cloned().unwrap();
                                self.new_tab(p)
                            }
                            "Tab" => self.at = i,
                            "Workspace" => {
                                for l in self.s.layouts[i].1.clone() {
                                    self.open_layout(l)
                                }
                            }
                            "Snippet" => self.paste(self.s.snippets[i].1.clone()),
                            _ => {}
                        }
                    } else {
                        self.action(&name)
                    }
                }
            }
        }
    }
    fn persist(&mut self, force: bool) {
        if !self.can_save || self.saved == self.s {
            return;
        }
        let t = self.changed.get_or_insert_with(Instant::now);
        if !force && t.elapsed() < Duration::from_millis(450) {
            self.ctx.request_repaint_after(Duration::from_millis(460));
            return;
        }
        if let Err(e) = self.s.save() {
            self.notice(format!("Could not save settings. {e}"));
            self.can_save = false;
        } else {
            self.saved = self.s.clone();
            self.changed = None
        }
    }
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = self.ctx.clone();
        self.apply_font();
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            if self.s.confirm
                && self
                    .tabs
                    .iter()
                    .flat_map(|t| &t.panes)
                    .any(Session::running)
                && !ask(
                    "Quit TermWiz?",
                    "Close all tabs and stop their running programs?",
                )
            {
                ctx.send_viewport_cmd(VC::CancelClose)
            } else {
                self.quitting = true
            }
        }
        if self.quitting {
            self.persist(true);
            return;
        }
        if let Some(rx) = &self.wsl
            && let Ok(ps) = rx.try_recv()
        {
            self.profiles.retain(|p| !p.name.starts_with("WSL · "));
            self.profiles.extend(ps);
            self.wsl = None;
        }
        let focus =
            ctx.input(|i| i.focused) && !self.settings && self.overlay.is_none() && !self.menu_open;
        for (i, t) in self.tabs.iter_mut().enumerate() {
            for (j, p) in t.panes.iter_mut().enumerate() {
                p.focus(focus && i == self.at && j == t.at);
                p.poll(&ctx, &self.s);
            }
        }
        if self.s.exit_close
            && self.pane().exit == Some(0)
            && !self.tab().pin
            && !self.settings
            && self.overlay.is_none()
        {
            self.close(false, false);
            if self.quitting {
                return;
            }
        }
        if ctx.current_pass_index() == 0 {
            self.keys();
        }
        let palette = wiz_ui::palette(&ctx);
        if !self.focus {
            self.header(ui);
        }
        if !self.settings && !self.focus {
            self.strip(ui);
            if self.s.status {
                self.status(ui);
                ctx.request_repaint_after(Duration::from_secs(1));
            }
        }
        if let Some((m, t)) = &self.message
            && t.elapsed().as_secs() < 5
        {
            egui::Panel::bottom("notice")
                .frame(Frame::new().inner_margin(8).fill(palette.surface))
                .show_inside(ui, |ui| {
                    ui.label(m);
                });
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(palette.bg))
            .show_inside(ui, |ui| {
                if self.settings {
                    self.preferences(ui)
                } else {
                    self.workspace(ui)
                }
            });
        if let Some(o) = self.overlay {
            self.popup(ui, o)
        }
        self.menu_open = egui::Popup::is_any_open(&ctx);
        if self.s.history != self.saved.history {
            for p in self.tabs.iter_mut().flat_map(|t| &mut t.panes) {
                p.set_history(self.s.history)
            }
        }
        self.persist(false);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.persist(true)
    }
}
