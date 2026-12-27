use super::*;
use crate::paint::col;
use egui::{FontFamily, Frame, RichText, Ui};
use wiz_ui::{
    Button, Icon, Slider, checkbox,
    settings::{SettingsPage, settings_card as card, settings_view},
    text_edit,
};
const PAGES: &[SettingsPage] = &[
    SettingsPage {
        id: "profiles",
        title: "Profiles",
        keywords: &[
            "shell",
            "WSL",
            "default",
            "directory",
            "arguments",
            "environment",
            "login",
        ],
    },
    SettingsPage {
        id: "colors",
        title: "Colors",
        keywords: &[
            "theme",
            "palette",
            "ANSI",
            "background",
            "selection",
            "ShellWiz",
        ],
    },
    SettingsPage {
        id: "type",
        title: "Text & cursor",
        keywords: &["font", "size", "spacing", "padding", "blink", "dim"],
    },
    SettingsPage {
        id: "window",
        title: "Window",
        keywords: &[
            "status",
            "clock",
            "always on top",
            "title",
            "PID",
            "start",
            "size",
            "palette",
            "light",
            "contrast",
            "border",
            "corners",
            "ShellWiz",
        ],
    },
    SettingsPage {
        id: "input",
        title: "Interaction",
        keywords: &[
            "mouse",
            "scrollback",
            "security",
            "paste",
            "copy",
            "bell",
            "close",
            "history",
        ],
    },
    SettingsPage {
        id: "keys",
        title: "Shortcuts",
        keywords: &["keyboard", "remap", "bindings", "hotkey"],
    },
    SettingsPage {
        id: "snips",
        title: "Snippets",
        keywords: &["paste", "text", "command"],
    },
    SettingsPage {
        id: "layouts",
        title: "Workspaces",
        keywords: &["tabs", "restore", "save", "pane", "layout"],
    },
    SettingsPage {
        id: "about",
        title: "About",
        keywords: &[
            "license",
            "open source",
            "data",
            "privacy",
            "reset",
            "version",
        ],
    },
];
fn slider(ui: &mut Ui, v: &mut f32, min: f32, max: f32, label: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.add(Slider::new(v, min..=max).step(if max > 3. { 1. } else { 0.01 }));
        ui.label(label);
    });
}

fn wiz_appearance(ui: &mut Ui) {
    use wiz_ui::{Corners, Line as Border, theme};
    wiz_ui::settings::palette_card(ui, PRODUCT);
    card(
        ui,
        "Window frame",
        Some("These controls change the appearance of all Wiz apps."),
        |ui| {
            let before = theme::look(ui.ctx());
            let mut look = before;
            ui.horizontal_wrapped(|ui| {
                ui.label("Corners");
                wiz_ui::dropdown(
                    ui,
                    "Window corners",
                    &mut look.frame.corners,
                    &[
                        (Corners::Square, "Square"),
                        (Corners::Small, "Slightly rounded"),
                        (Corners::Round, "Round"),
                    ],
                );
                ui.label("Border");
                wiz_ui::dropdown(
                    ui,
                    "Border width",
                    &mut look.frame.line,
                    &[(Border::Thin, "Thin"), (Border::Thick, "Thick")],
                );
            });
            ui.horizontal_wrapped(|ui| {
                wiz_ui::switch(ui, &mut look.light, "Light mode");
                wiz_ui::switch(ui, &mut look.contrast, "High contrast");
            });
            let error = ui.id().with("write_wiz_look");
            if look != before {
                match theme::write_look(look) {
                    Ok(()) => {
                        theme::apply_look(ui.ctx(), PRODUCT, look);
                        ui.data_mut(|d| d.remove::<String>(error));
                    }
                    Err(e) => {
                        ui.data_mut(|d| d.insert_temp(error, e.to_string()));
                    }
                }
            }
            if let Some(message) = ui.data(|d| d.get_temp::<String>(error)) {
                ui.colored_label(wiz_ui::palette(ui.ctx()).danger, message);
            }
        },
    );
}
fn preview(ui: &mut Ui, s: &Settings) {
    Frame::new()
        .fill(col(s.colors[0]))
        .corner_radius(8)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                for (text, i) in [
                    ("~/projects  ", 6),
                    ("main  ", 8),
                    ("❯ ", 2),
                    ("cargo test", 1),
                    ([" █", " │", " _"][s.cursor.min(2)], 2),
                ] {
                    ui.label(
                        RichText::new(text)
                            .monospace()
                            .size(s.size)
                            .color(col(s.colors[i])),
                    );
                }
            });
            ui.label(
                RichText::new("Finished  •  12 passed")
                    .monospace()
                    .size(s.size)
                    .color(col(s.colors[1])),
            );
        });
}
impl App {
    pub(crate) fn apply_font(&mut self) {
        if self.font == self.s.font {
            return;
        }
        self.font = self.s.font.clone();
        let mut fonts = self.ctx.fonts(|f| f.definitions().clone());
        fonts.font_data.remove("Terminal");
        let family = fonts.families.get_mut(&FontFamily::Monospace).unwrap();
        family.retain(|n| n != "Terminal");
        if !self.font.as_os_str().is_empty() {
            let data = std::fs::metadata(&self.font)
                .ok()
                .filter(|m| m.is_file() && m.len() <= 32 * 1024 * 1024)
                .and_then(|_| std::fs::read(&self.font).ok());
            if let Some(data) = data
                && skrifa::FontRef::new(&data).is_ok()
            {
                fonts
                    .font_data
                    .insert("Terminal".into(), egui::FontData::from_owned(data).into());
                family.insert(0, "Terminal".into());
            } else {
                self.notice("Could not load font. Choose a valid TTF or OTF under 32 MiB.");
                self.s.font.clear();
            }
        }
        self.ctx.set_fonts(fonts);
    }
    pub(crate) fn preferences(&mut self, ui: &mut Ui) {
        let mut pages = self.pages.clone();
        Frame::new().show(ui,|ui|{
 settings_view(ui,&mut pages,PAGES,|ui,id|{
 egui::ScrollArea::vertical().id_salt(id).auto_shrink([false,false]).show(ui,|ui|{
 match id{
 "profiles"=>self.profiles_page(ui),
 "colors"=>{
 preview(ui,&self.s);
 card(ui,"Terminal palette",Some("Choose a starting point, then fine-tune individual colors."),|ui|{
 ui.horizontal_wrapped(|ui|for(i,(name,values))in config::THEMES.iter().enumerate(){
 let active=self.s.colors==config::theme(i);
 let label=RichText::new(*name).color(col(config::rgb(values[1])));
 if ui.add(egui::Button::new(label).fill(col(config::rgb(values[0]))).stroke((if active{2.}else{1.},col(config::rgb(values[2]))))).clicked(){self.s.colors=config::theme(i)}
 });
 ui.horizontal_wrapped(|ui|for(i,n)in ["Background","Text","Cursor","Selection"].iter().enumerate(){ui.color_edit_button_srgb(&mut self.s.colors[i]);ui.label(*n);});
 });
 card(ui,"ANSI colors",Some("Standard and bright variants"),|ui|{
 for j in 0..2{ui.horizontal_wrapped(|ui|{for i in 0..8{ui.color_edit_button_srgb(&mut self.s.colors[4+j*8+i]).on_hover_text(["Black","Red","Green","Yellow","Blue","Magenta","Cyan","White"][i]);}});}
 checkbox(ui,&mut self.s.bright,"Use bright colors for bold text");
 });
 }
 "type"=>{
 preview(ui,&self.s);let s=&mut self.s;
 card(ui,"Typeface",Some("Use a local monospaced TTF or OTF for best alignment."),|ui|{
 ui.horizontal_wrapped(|ui|{
 if ui.add(Button::secondary(Icon::Folder,"Choose font")).clicked()&&let Some(path)=rfd::FileDialog::new().add_filter("Monospace font",&["ttf","otf"]).pick_file(){s.font=path}
 if s.font.as_os_str().is_empty(){ui.label("Hack · bundled");}else{ui.label(s.font.file_name().unwrap_or_default().to_string_lossy());if ui.add(Button::secondary(Icon::Refresh,"Use bundled")).clicked(){s.font.clear()}}
 });
 slider(ui,&mut s.size,9.,42.,"Font size");
 slider(ui,&mut s.spacing,1.,2.,"Line height");
 slider(ui,&mut s.padding,0.,48.,"Pane padding");
 slider(ui,&mut s.dim,0.,0.8,"Dim inactive panes");
 });
 card(ui,"Cursor",None,|ui|{ui.horizontal_wrapped(|ui|for(i,n)in ["Block","Bar","Underline"].iter().enumerate(){wiz_ui::radio_value(ui,&mut s.cursor,i,n);});checkbox(ui,&mut s.blink,"Blink while focused");});
 }
 "window"=>{
 card(ui,"Wiz appearance",Some("Terminal colors are independent of the window."),|ui|{
 if wiz_ui::switch(ui,&mut self.s.shell_theme,"Follow shared Wiz settings").changed(){configure(&self.ctx,&self.s);self.font.clear();}
 });
 if self.s.shell_theme {wiz_appearance(ui);}
 card(ui,"Startup",Some("Dimensions apply to new windows."),|ui|{
 slider(ui,&mut self.s.width,720.,3840.,"Width");slider(ui,&mut self.s.height,440.,2160.,"Height");checkbox(ui,&mut self.s.maximized,"Start maximized");
 if checkbox(ui,&mut self.s.top,"Always on top").changed(){self.top()}
 });
 card(ui,"Session details",None,|ui|{
 checkbox(ui,&mut self.s.status,"Show the status bar");checkbox(ui,&mut self.s.pid,"Show process ID");checkbox(ui,&mut self.s.clock,"Show local clock");checkbox(ui,&mut self.s.title,"Allow shell-provided tab titles");
 });
 }
 "input"=>{
 let s=&mut self.s;
 card(ui,"Safety & clipboard",Some("Programs run with your account permissions. Settings and snippets are plain text."),|ui|{
 checkbox(ui,&mut s.warn,"Confirm multiline, control-character and large pastes");checkbox(ui,&mut s.confirm,"Confirm before closing running sessions");checkbox(ui,&mut s.auto_copy,"Copy text when selected");checkbox(ui,&mut s.paste_right,"Right-click to paste instead of opening the menu");checkbox(ui,&mut s.exit_close,"Close the active pane on successful exit");
 });
 card(ui,"Terminal",None,|ui|{
 ui.horizontal_wrapped(|ui| {ui.add(Slider::new(&mut s.history,0..=100000));ui.label("Scrollback lines");});
 ui.horizontal_wrapped(|ui| {ui.add(Slider::new(&mut s.speed,1..=20));ui.label("Wheel speed");});
 checkbox(ui,&mut s.follow,"Return to the bottom on input");checkbox(ui,&mut s.scrollbars,"Show scrollbars");checkbox(ui,&mut s.bell,"Flash the border on bell");checkbox(ui,&mut s.mouse,"Report mouse events to terminal apps (Shift overrides)");
 });
 }
 "keys"=>{
 card(ui,"Keyboard shortcuts",Some("Choose a command and press a key. The prefix is Ctrl+Shift, or Command+Shift on Mac. Esc cancels."),|ui|{
 if ui.add(Button::secondary(Icon::Refresh,"Restore shortcut defaults")).clicked(){self.s.keys.clear();self.capture=None}
 egui::Grid::new("bindings").num_columns(2).spacing([24.,6.]).show(ui,|ui|{
 for (a,k) in input::ACTIONS{
 ui.label(*a);let key=input::binding(&self.s,a,k);
 let label=if self.capture.as_deref()==Some(*a){"Press a key…"}else if key.is_empty(){"Assign"}else{key};
 if ui.add(Button::new(wiz_ui::Role::Secondary,None,label)).clicked(){self.capture=Some(a.to_string())}ui.end_row();
 }
 });
 });
 }
 "snips"=>{
 card(ui,"Saved snippets",Some("Insert from the clipboard menu or Commands. Avoid passwords and API keys."),|ui|{
 if ui.add(Button::primary(Icon::Plus,"Add snippet")).clicked(){self.s.snippets.push(("New snippet".into(),String::new()))}
 let mut remove=None;
 for(i,(name,text))in self.s.snippets.iter_mut().enumerate(){ui.push_id(i,|ui|{
 ui.horizontal(|ui|{ui.add(text_edit(ui,name));if ui.add(Button::icon(Icon::Trash,"Remove snippet")).clicked(){remove=Some(i)}});
 ui.add(egui::TextEdit::multiline(text).code_editor().desired_rows(2).desired_width(f32::INFINITY));
 });}
 if let Some(i)=remove{self.s.snippets.remove(i);}
 });
 }
 "layouts"=>card(ui,"Saved workspaces",Some("Save the current layout from Commands. Opening adds fresh shells to your window."),|ui|{
 let mut remove=None;let mut restore=None;
 for (i,(name,tabs)) in self.s.layouts.iter().enumerate(){ui.horizontal_wrapped(|ui|{
 ui.label(format!("{name}  ·  {} tabs",tabs.len()));if ui.add(Button::secondary(Icon::Play,"Open")).clicked(){restore=Some(tabs.clone())}
 if ui.add(Button::icon(Icon::Trash,"Remove layout")).clicked(){remove=Some(i)}
 });}
 if let Some(i)=remove{self.s.layouts.remove(i);}
 if let Some(tabs)=restore{for t in tabs{self.open_layout(t)}}
 if ui.add(Button::primary(Icon::Plus,"Save workspace")).clicked(){self.settings=false;self.overlay(Overlay::Workspace)}
 }),
 _=>{card(ui,"TermWiz",Some(concat!("Version ",env!("CARGO_PKG_VERSION"),"  ·  Apache-2.0  ·  BatchRouter")),|ui|{
 ui.label("Native Rust terminal with Alacritty, portable-pty, DesignWiz and CoreWiz. No telemetry or automatic session logs.");
 ui.hyperlink_to("Source and feature guide","https://github.com/BatchRouter/TermWiz");
 if let Ok(path)=Settings::path(){ui.label(path.display().to_string());}
 if !self.can_save{ui.colored_label(egui::Color32::LIGHT_RED,"Settings are read-only. Check the settings file and restart.");}
 if ui.add(Button::secondary(Icon::Refresh,"Reset preferences")).clicked()&&ask("Reset preferences?","Restore defaults while keeping your profiles, workspaces and snippets?"){
 let old=std::mem::take(&mut self.s);self.s.custom=old.custom;self.s.layouts=old.layouts;self.s.snippets=old.snippets;configure(&self.ctx,&self.s);self.top();
 }
 });}
 }
 });
 });
 });
        self.pages = pages;
    }
    fn profiles_page(&mut self, ui: &mut Ui) {
        if let Some((index, p)) = &mut self.editor {
            let mut save = false;
            let mut cancel = false;
            card(
                ui,
                "Shell profile",
                Some("Only add trusted programs. Each argument goes in its own field."),
                |ui| {
                    ui.label("Profile name");
                    ui.add(text_edit(ui, &mut p.name).desired_width(f32::INFINITY));
                    for (label, path, is_folder) in [
                        ("Executable", &mut p.exe, false),
                        ("Starting folder (empty uses home)", &mut p.cwd, true),
                    ] {
                        ui.label(label);
                        ui.horizontal(|ui| {
                            let mut text = path.display().to_string();
                            if ui
                                .add(
                                    text_edit(ui, &mut text)
                                        .desired_width((ui.available_width() - 54.).max(60.)),
                                )
                                .changed()
                            {
                                *path = text.into();
                            }
                            if ui.add(Button::icon(Icon::Folder, "Browse")).clicked()
                                && let Some(selected) = if is_folder {
                                    rfd::FileDialog::new().pick_folder()
                                } else {
                                    rfd::FileDialog::new().pick_file()
                                }
                            {
                                *path = selected
                            }
                        });
                    }
                    let mut remove = None;
                    for (i, arg) in p.args.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add(text_edit(ui, arg));
                            if ui.add(Button::icon(Icon::Trash, "Remove")).clicked() {
                                remove = Some(i)
                            }
                        });
                    }
                    if let Some(i) = remove {
                        p.args.remove(i);
                    }
                    if ui.add(Button::secondary(Icon::Plus, "Argument")).clicked() {
                        p.args.push(String::new())
                    }
                    ui.label("Environment · stored in plain text");
                    let mut remove = None;
                    for (i, (k, v)) in p.vars.iter_mut().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(text_edit(ui, k).hint_text("NAME").desired_width(125.));
                            ui.add(text_edit(ui, v).hint_text("Value").desired_width(165.));
                            if ui.add(Button::icon(Icon::Trash, "Remove")).clicked() {
                                remove = Some(i)
                            }
                        });
                    }
                    if let Some(i) = remove {
                        p.vars.remove(i);
                    }
                    if ui.add(Button::secondary(Icon::Plus, "Variable")).clicked() {
                        p.vars.push(Default::default())
                    }
                    ui.horizontal(|ui| {
                        let mut on = p.tint.is_some();
                        if checkbox(ui, &mut on, "Custom tab and cursor color").changed() {
                            p.tint = on.then_some(self.s.colors[2])
                        }
                        if let Some(color) = &mut p.tint {
                            ui.color_edit_button_srgb(color);
                        }
                    });
                    let duplicate = self.profiles.iter().any(|q| q.name == p.name)
                        || self
                            .s
                            .custom
                            .iter()
                            .enumerate()
                            .any(|(i, q)| Some(i) != *index && q.name == p.name);
                    if duplicate {
                        ui.label("Choose a unique profile name.");
                    } else if let Err(e) = p.validate() {
                        ui.label(e.to_string());
                    }
                    ui.horizontal(|ui| {
                        save = ui
                            .add_enabled(
                                !duplicate && p.validate().is_ok(),
                                Button::primary(Icon::Check, "Save profile"),
                            )
                            .clicked();
                        cancel = ui.add(Button::quiet(Icon::Close, "Cancel")).clicked();
                    });
                },
            );
            if save {
                if let Some(i) = *index {
                    let old = &self.s.custom[i].name;
                    if self.s.default == *old {
                        self.s.default = p.name.clone()
                    }
                    self.s.custom[i] = p.clone();
                } else {
                    self.s.custom.push(p.clone())
                }
            }
            if save || cancel {
                self.editor = None
            }
            return;
        }
        let mut editor = None;
        let mut remove = None;
        let mut start = None;
        let default = self.default_profile().name;
        card(
            ui,
            "Shell profiles",
            Some(
                "Choose the default for new tabs. Duplicate a detected shell to change how it starts.",
            ),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.add(Button::primary(Icon::Plus, "Add profile")).clicked() {
                        editor = Some((None, Profile::default()))
                    }
                    if ui.add(Button::quiet(Icon::Refresh, "Rescan")).clicked() {
                        self.discover()
                    }
                });
                for (i, p) in self
                    .s
                    .custom
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (Some(i), p))
                    .chain(self.profiles.iter().map(|p| (None, p)))
                {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(Button::tab(
                                p.name == default,
                                if p.name == default {
                                    Icon::Check
                                } else {
                                    Icon::Code
                                },
                                &p.name,
                            ))
                            .on_hover_text("Use for new tabs")
                            .clicked()
                        {
                            self.s.default = p.name.clone()
                        }
                        if ui
                            .add(Button::icon(Icon::Play, "Open in new tab"))
                            .clicked()
                        {
                            start = Some(p.clone())
                        }
                        if ui
                            .add(Button::icon(Icon::Copy, "Duplicate profile"))
                            .clicked()
                        {
                            let mut q = p.clone();
                            q.name.push_str(" copy");
                            editor = Some((None, q))
                        }
                        if let Some(i) = i {
                            if ui.add(Button::icon(Icon::Edit, "Edit profile")).clicked() {
                                editor = Some((Some(i), p.clone()))
                            }
                            if ui
                                .add(Button::icon(Icon::Trash, "Delete profile"))
                                .clicked()
                                && ask("Delete profile?", &p.name)
                            {
                                remove = Some(i)
                            }
                        }
                    });
                    ui.label(
                        RichText::new(p.exe.display().to_string())
                            .size(12.)
                            .color(wiz_ui::palette(ui.ctx()).muted),
                    );
                }
            },
        );
        self.editor = editor;
        if let Some(i) = remove
            && self.s.custom.remove(i).name == self.s.default
        {
            self.s.default.clear()
        }
        if let Some(p) = start {
            self.new_tab(p)
        }
    }
}
