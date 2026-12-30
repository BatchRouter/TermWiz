use crate::config::Settings;
pub fn indexed(s: &Settings, i: usize) -> [u8; 3] {
    match i {
        0..=15 => s.colors[i + 4],
        16..=231 => {
            let v = i - 16;
            let cube = [0, 95, 135, 175, 215, 255];
            [cube[v / 36], cube[v / 6 % 6], cube[v % 6]]
        }
        232..=255 => [8 + 10 * (i - 232) as u8; 3],
        257 => s.colors[0],
        258 => s.colors[2],
        259..=266 => s.colors[i - 259 + 4],
        _ => s.colors[1],
    }
}
use crate::session::Session;
use alacritty_terminal::{
    grid::{Dimensions, Scroll},
    index::{Column, Line, Point, Side},
    selection::{Selection, SelectionType},
    term::{TermMode, cell::Flags},
    vte::ansi::Color,
};
use eframe::egui::{self, Color32, FontId, Rect, pos2, vec2};
use std::time::Duration;
use wiz_ui::{Notice, NoticeAnswer};
pub fn col([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn color(s: &Settings, c: Color, bold: bool) -> Color32 {
    let i = match c {
        Color::Named(n) => n as usize,
        Color::Indexed(i) => i as usize,
        Color::Spec(rgb) => return Color32::from_rgb(rgb.r, rgb.g, rgb.b),
    };
    col(indexed(
        s,
        if i < 8 && bold && s.bright { i + 8 } else { i },
    ))
}
impl Session {
    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: &Settings,
        active: bool,
        action: &mut Option<String>,
    ) -> bool {
        let ctx = ui.ctx().clone();
        let font = FontId::monospace(s.size);
        let step = vec2(
            ui.fonts_mut(|f| f.glyph_width(&font, 'M')).max(4.),
            (s.size * s.spacing).round(),
        );
        let area = rect.shrink(s.padding.min(rect.height() * 0.1).min(rect.width() * 0.1));
        let cols = (((area.width() - 6.) / step.x) as usize).clamp(2, 1000);
        let rows = ((area.height() / step.y) as usize).clamp(1, 500);
        self.resize(cols, rows);
        let response = ui
            .allocate_rect(rect, egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Text);
        let mut clicked = response.clicked()
            || response.secondary_clicked()
            || response.drag_started()
            || response.is_pointer_button_down_on();
        let offset = self.term.grid().display_offset();
        let (mods, delta, mouse, down) = ui.input(|i| {
            (
                i.modifiers,
                i.smooth_scroll_delta.y,
                i.pointer.hover_pos(),
                i.pointer.primary_down(),
            )
        });
        let mode = *self.term.mode();
        let report = s.mouse && !mods.shift && mode.intersects(TermMode::MOUSE_MODE);
        let mut info = None;
        if let Some(pos) = mouse
            && (response.hovered() || response.dragged() || response.drag_stopped())
        {
            let relative = (pos - area.min) / step;
            let x = (relative.x as usize).min(cols - 1);
            let y = (relative.y as usize).min(rows - 1);
            let point = Point::new(Line(y as i32 - offset as i32), Column(x));
            if delta != 0. && !mods.ctrl {
                self.scroll += delta / 40. * s.speed as f32;
                let n = (self.scroll as i32).clamp(-100, 100);
                self.scroll -= n as f32;
                if report {
                    for _ in 0..n.unsigned_abs() {
                        self.mouse(if n > 0 { 64 } else { 65 }, x, y, false)
                    }
                } else if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL)
                    && !mods.shift
                {
                    self.input(
                        (if n > 0 { "\x1bOA" } else { "\x1bOB" }).repeat(n.unsigned_abs() as usize),
                        true,
                    )
                } else {
                    self.term.scroll_display(Scroll::Delta(n))
                }
            }
            if report {
                for (b, id) in [
                    (egui::PointerButton::Primary, 0),
                    (egui::PointerButton::Middle, 1),
                    (egui::PointerButton::Secondary, 2),
                ] {
                    if ui.input(|i| i.pointer.button_pressed(b)) {
                        self.mouse(id, x, y, false)
                    }
                    if ui.input(|i| i.pointer.button_released(b)) {
                        self.mouse(id, x, y, true)
                    }
                }
                if self.last_mouse != Some((x, y))
                    && (mode.contains(TermMode::MOUSE_MOTION)
                        || (down && mode.contains(TermMode::MOUSE_DRAG)))
                {
                    self.mouse(if down { 32 } else { 35 }, x, y, false)
                }
                self.last_mouse = Some((x, y));
            } else {
                let side = if relative.x.fract() < 0.5 {
                    Side::Left
                } else {
                    Side::Right
                };
                if response.triple_clicked() || response.double_clicked() {
                    self.term.selection = Some(Selection::new(
                        if response.triple_clicked() {
                            SelectionType::Lines
                        } else {
                            SelectionType::Semantic
                        },
                        point,
                        side,
                    ));
                } else if response.clicked() {
                    self.term.selection = None;
                }
                if response.drag_started() {
                    let start = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
                    let v = (start - area.min) / step;
                    self.term.selection = Some(Selection::new(
                        if mods.alt {
                            SelectionType::Block
                        } else {
                            SelectionType::Simple
                        },
                        Point::new(
                            Line((v.y as usize).min(rows - 1) as i32 - offset as i32),
                            Column((v.x as usize).min(cols - 1)),
                        ),
                        Side::Left,
                    ));
                }
                if response.dragged()
                    && let Some(sel) = &mut self.term.selection
                {
                    sel.update(point, side);
                }
                if s.auto_copy
                    && (response.drag_stopped()
                        || response.double_clicked()
                        || response.triple_clicked())
                    && let Some(text) = self.term.selection_to_string()
                {
                    ctx.copy_text(text)
                }
                if response.secondary_clicked() && s.paste_right {
                    *action = Some("Paste".into())
                }
                if mods.command && response.clicked() {
                    let cell = &self.term.grid()[point];
                    if let Some(link) = cell.hyperlink() {
                        info = Some(link.uri().to_string())
                    }
                }
            }
        }
        if !report && !s.paste_right {
            response.context_menu(|ui| {
                for a in [
                    "Copy selection",
                    "Paste",
                    "Select all",
                    "Find",
                    "Quick copy",
                    "Split right",
                    "Split below",
                    "Lock input",
                    "Save transcript",
                    "Close pane",
                ] {
                    if ui.button(a).clicked() {
                        *action = Some(a.to_string());
                        ui.close();
                    }
                }
            });
        }
        if let Some(url) = info {
            ctx.copy_text(url);
        }
        let painter = ui.painter().with_clip_rect(rect);
        let bg = col(s.colors[0]);
        let accent = col(self.profile.tint.unwrap_or(s.colors[2]));
        painter.rect_filled(rect, 0, bg);
        let content = self.term.renderable_content();
        let offset = content.display_offset;
        let origin = area.min;
        let cell_rect = |p: Point| {
            Rect::from_min_size(
                origin + vec2(p.column.0 as f32, (p.line.0 + offset as i32) as f32) * step,
                step,
            )
        };
        let selected = col(s.colors[3]);
        let show = active && self.focused && mode.contains(TermMode::SHOW_CURSOR) && self.running();
        let on = !s.blink || self.last_input.elapsed().as_millis() % 1100 < 650;
        if show && s.blink {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        for item in content.display_iter {
            let f = item.cell.flags;
            let mut r = cell_rect(item.point);
            let mut fg = color(s, item.cell.fg, f.contains(Flags::BOLD));
            let mut fill = color(s, item.cell.bg, false);
            if f.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut fill)
            }
            if f.contains(Flags::DIM) {
                fg = fg.gamma_multiply(0.65)
            }
            if content
                .selection
                .as_ref()
                .is_some_and(|sel| sel.contains(item.point))
            {
                fill = selected;
                fg = col(s.colors[1])
            }
            let cursor = show && on && item.point == content.cursor.point;
            if cursor && s.cursor == 0 {
                fill = accent;
                fg = bg
            }
            if fill != bg {
                painter.rect_filled(r, 0, fill);
            }
            if f.contains(Flags::WIDE_CHAR) {
                r.max.x += step.x
            }
            if !f.intersects(Flags::HIDDEN | Flags::WIDE_CHAR_SPACER) && item.cell.c != ' ' {
                let mut text = item.cell.c.to_string();
                if let Some(extra) = item.cell.zerowidth() {
                    text.extend(extra)
                }
                let galley = painter.layout_no_wrap(text, font.clone(), fg);
                let pos = pos2(r.left(), r.center().y - galley.size().y * 0.5);
                if f.contains(Flags::BOLD) {
                    painter.galley(pos + vec2(0.6, 0.), galley.clone(), fg);
                }
                painter.galley(pos, galley, fg);
            }
            if f.intersects(Flags::ALL_UNDERLINES) || item.cell.hyperlink().is_some() {
                painter.hline(r.x_range(), r.bottom() - 2., (1., fg));
            }
            if f.contains(Flags::STRIKEOUT) {
                painter.hline(r.x_range(), r.center().y, (1., fg));
            }
            if cursor && s.cursor == 1 {
                painter.vline(r.left() + 1., r.y_range(), (2., accent));
            }
            if cursor && s.cursor == 2 {
                painter.hline(r.x_range(), r.bottom() - 1., (2., accent));
            }
        }
        if !active {
            painter.rect_filled(rect, 0, Color32::from_black_alpha((s.dim * 255.) as u8));
        }
        if s.scrollbars && self.term.history_size() > 0 {
            let h = rect.height();
            let len = (h * rows as f32 / self.term.total_lines() as f32)
                .max(16.)
                .min(h);
            let y =
                rect.bottom() - len - (h - len) * offset as f32 / self.term.history_size() as f32;
            let rail = Rect::from_min_max(pos2(rect.right() - 9., rect.top()), rect.max);
            let handle = ui.interact(rail, ui.id().with("scroll"), egui::Sense::click_and_drag());
            if (handle.dragged() || handle.clicked())
                && let Some(pos) = handle.interact_pointer_pos()
            {
                let desired = ((rect.bottom() - pos.y - len * 0.5) / (h - len).max(1.))
                    .clamp(0., 1.)
                    * self.term.history_size() as f32;
                self.term
                    .scroll_display(Scroll::Delta(desired as i32 - offset as i32));
            }
            painter.rect_filled(
                Rect::from_min_size(pos2(rect.right() - 6., y), vec2(4., len)),
                2,
                if handle.hovered() {
                    accent
                } else {
                    accent.gamma_multiply(0.35)
                },
            );
        }
        if self.locked {
            painter.text(
                rect.right_top() - vec2(16., -8.),
                egui::Align2::RIGHT_TOP,
                "READ ONLY",
                FontId::proportional(12.),
                accent,
            );
        }
        if let Some(msg) = self
            .error
            .clone()
            .or_else(|| self.exit.map(|c| format!("Exited with code {c}")))
        {
            // In a narrow pane the button stands below the message.
            let height = if rect.width() < 320. { 76. } else { 38. };
            let r = Rect::from_min_size(
                rect.left_bottom() - vec2(0., height),
                vec2(rect.width(), height),
            );
            painter.rect_filled(r, 0, wiz_ui::palette(&ctx).panel);
            let mut strip = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(12., 3.))));
            strip.set_clip_rect(r);
            let notice = if self.error.is_none() && self.exit == Some(0) {
                Notice::info(&msg)
            } else {
                Notice::error(&msg)
            };
            let recovery = if self.unavailable {
                "New tab"
            } else {
                "Restart shell"
            };
            if notice.compact().action(recovery).show(&mut strip) == Some(NoticeAnswer::Action) {
                *action = Some(recovery.into());
                // Route the action through the pane that owns the notice.
                clicked = true;
            }
        }
        if self
            .bell
            .is_some_and(|t| t.elapsed() < Duration::from_millis(400))
        {
            painter.rect_stroke(rect, 0, (3., accent), egui::StrokeKind::Inside);
            ctx.request_repaint_after(Duration::from_millis(400));
        }
        clicked
    }
    fn mouse(&mut self, code: u8, x: usize, y: usize, up: bool) {
        let data = if self.term.mode().contains(TermMode::SGR_MOUSE) {
            format!(
                "\x1b[<{code};{};{}{}",
                x + 1,
                y + 1,
                if up { 'm' } else { 'M' }
            )
        } else if x < 95 && y < 95 {
            format!(
                "\x1b[M{}{}{}",
                (32 + if up { 3 } else { code }) as char,
                (33 + x as u8) as char,
                (33 + y as u8) as char
            )
        } else {
            return;
        };
        self.input(data, false);
    }
}
