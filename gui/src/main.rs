//! Lunar Lake Monitor. Shows which parts of the SoC prevent deep idle, and changes the supported settings.
mod data;
mod registers;
mod tray;

use data::{Decoder, Event, Frame, Stream};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Mesh, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use egui_plot::{HoverPosition, Line, Plot, PlotPoints};
use serde_json::Value;
use std::{
    cell::Cell,
    collections::{BTreeMap, VecDeque},
    rc::Rc,
    sync::mpsc::{Receiver, channel},
};

// Night sky, moonlight for "awake", blue for data.
const NIGHT_TOP: Color32 = Color32::from_rgb(0x22, 0x31, 0x55);
const NIGHT_LOW: Color32 = Color32::from_rgb(0x10, 0x19, 0x30);
const MOON: Color32 = Color32::from_rgb(0xFF, 0xE3, 0xA8);
const SERIES: Color32 = Color32::from_rgb(0x5A, 0xA6, 0xF5);
const TEXT: Color32 = Color32::from_rgb(0xF1, 0xF4, 0xFB);
const MUTED: Color32 = Color32::from_rgb(0xB4, 0xC0, 0xD9);
const HISTORY: usize = 300;

fn glass(alpha: u8) -> Color32 {
    Color32::from_white_alpha(alpha)
}
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}
/// Night blue, then amber, then moonlight. The amber step prevents a grey middle.
fn glow_fill(t: f32) -> Color32 {
    let (night, amber) = (Color32::from_rgb(0x2B, 0x3A, 0x5E), Color32::from_rgb(0xB0, 0x7C, 0x4A));
    if t < 0.6 { mix(night, amber, t / 0.6) } else { mix(amber, MOON, (t - 0.6) / 0.4) }
}
fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

/// Blocks of the floorplan: name, counters, position in a 100 x 60 grid, explanation.
struct Block {
    name: &'static str,
    keys: &'static [&'static str],
    at: [f32; 4],
    help: &'static str,
}
const BLOCKS: &[Block] = &[
    Block { name: "P-cores", keys: &["CLUSTER0"], at: [0.0, 0.0, 34.0, 25.0], help: "The four fast cores. They should be off most of the time when you do nothing." },
    Block { name: "LP-E cores", keys: &["CLUSTER1"], at: [0.0, 26.0, 34.0, 45.0], help: "The four low-power cores for background work. If they are often active at idle, set EPB to 8 on the Settings page." },
    Block { name: "Graphics", keys: &["_GT"], at: [35.0, 0.0, 72.0, 29.0], help: "Draws the desktop, video and games." },
    Block { name: "AI engine (NPU)", keys: &["VPU"], at: [73.0, 0.0, 100.0, 21.0], help: "Used only by programs with AI functions." },
    Block { name: "Media", keys: &["MEDIA"], at: [35.0, 30.0, 53.0, 45.0], help: "Plays and records video." },
    Block { name: "Display", keys: &["_DE_"], at: [54.0, 30.0, 72.0, 45.0], help: "Sends the picture to the screen. Some activity is normal while the screen is on." },
    Block { name: "Camera", keys: &["IPU"], at: [73.0, 22.0, 100.0, 32.5], help: "Processes the camera picture. This is not the USB camera itself." },
    Block { name: "Timers", keys: &["TNTE", "NDE", "IRT", "LTR", "DEMOTION"], at: [73.0, 33.5, 100.0, 45.0], help: "Scheduled wake-ups, and devices that need a fast reply." },
    Block { name: "Ports and Wi-Fi", keys: &["CHIPSET"], at: [0.0, 48.0, 100.0, 60.0], help: "USB, Thunderbolt, PCIe (SSD) and Wi-Fi." },
];

/// Address to hexadecimal values of CPU 0 and CPU 4.
type Regs = BTreeMap<String, Vec<Option<String>>>;
/// Helper name, title, explanation, options (value, label).
type Knob<'a> = (&'static str, &'static str, &'static str, Vec<(&'a str, &'a str)>);

/// The values with the lowest measured power.
const BEST: [(&str, &str); 4] = [("epb", "8"), ("epp", "255"), ("governor", "menu"), ("usb", "auto")];

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Overview,
    Registers,
    Sleep,
    Settings,
}

/// All settings with their options.
fn knobs<'a>(s: &'a BTreeMap<&'static str, String>) -> Vec<Knob<'a>> {
    let gov = s.get("governors").map(|g| g.split_whitespace().map(|g| (g, g)).collect()).unwrap_or_default();
    vec![
        ("lpe", "Use only the low-power cores", "Runs everything on the four LP-E cores. Saves power in light work and makes heavy work slower.", vec![("on", "On"), ("off", "Off")]),
        ("epb", "Idle saving (EPB)", "How strongly the processor prefers to save power. 0 is performance, 15 is maximum saving.", vec![("0", "0"), ("4", "4"), ("6", "6"), ("8", "8"), ("15", "15")]),
        ("epp", "Speed or battery life (EPP)", "How fast the clock increases under load. Efficient saves power, Fast reacts sooner.", vec![("255", "Efficient"), ("192", "Balanced"), ("128", "Fast")]),
        ("governor", "Idle method", "The kernel method (governor) that selects how deeply the cores sleep between tasks.", gov),
        ("pl2", "Power limit, short peaks", "Maximum processor power for a few seconds (PL2).", vec![("10", "10 W"), ("15", "15 W"), ("25", "25 W"), ("37", "37 W")]),
        ("pl1", "Power limit, long tasks", "Maximum processor power for continuous work (PL1). A lower limit also gives less heat.", vec![("8", "8 W"), ("10", "10 W"), ("14", "14 W"), ("17", "17 W"), ("25", "25 W")]),
        ("maxperf", "Maximum clock", "Limits the speed of all cores, in percent of the highest clock.", vec![("50", "50 %"), ("70", "70 %"), ("100", "100 %")]),
        ("usb", "Sleep of built-in USB devices", "Lets the camera and the fingerprint reader turn off while you do not use them.", vec![("auto", "On"), ("on", "Off")]),
        ("aspm", "PCIe power saving", "Lets the connections to devices such as the SSD rest (ASPM). Strongest can make some SSDs unstable.", vec![("default", "Firmware"), ("powersave", "Strong"), ("powersupersave", "Strongest")]),
    ]
}

/// Sets each available setting to its recommended value.
fn set_best(now: &BTreeMap<&'static str, String>) -> Result<(), String> {
    BEST.iter().filter(|(k, v)| now.get(k).is_some_and(|c| c != v)).try_for_each(|(k, v)| data::run_helper(&["set", k, v]).map(drop))
}

/// Tray picture from assets/icon.txt, readable at 22 pixels. Each pixel is enlarged `n` times: width, RGBA bytes.
fn icon(n: usize) -> (u32, Vec<u8>) {
    let (palette, art) = include_str!("../assets/icon.txt").split_once("\n\n").unwrap();
    let color = |c: char| palette.lines().find(|l| l.starts_with(c)).and_then(|l| u32::from_str_radix(&l[2..], 16).ok()).map_or([0; 4], |v| (v << 8 | 255).to_be_bytes());
    let rows: Vec<Vec<u8>> = art.lines().map(|l| l.chars().flat_map(|c| color(c).repeat(n)).collect()).collect();
    ((rows.len() * n) as u32, rows.iter().flat_map(|r| r.repeat(n)).collect())
}

/// Connection between the window and the tray entry.
#[derive(Clone)]
struct Link {
    /// The tray asks for the window, with an error text if a change failed.
    asks: Rc<Receiver<Option<String>>>,
    /// True if the window closes to the tray.
    hide: Rc<Cell<bool>>,
    tray: bool,
}

struct App {
    link: Link,
    decoder: Decoder,
    stream: Option<Stream>,
    last: Option<Box<Value>>,
    history: VecDeque<Frame>,
    tab: Tab,
    secs: u32,
    paused: bool,
    follow_focus: bool,
    error: Option<String>,
    regs: Option<Result<Regs, String>>,
    filter: String,
    settings: BTreeMap<&'static str, String>,
    permanent: Vec<(&'static str, Option<String>)>,
    awake_usb: Vec<String>,
    checks: Vec<(&'static str, bool, String)>,
    sleeping: Option<Receiver<Result<String, String>>>,
    slept: Option<Result<String, String>>,
    notice: Option<(bool, String)>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, link: Link) -> Self {
        theme(&cc.egui_ctx);
        Self {
            link,
            decoder: Decoder::new(),
            stream: None,
            last: None,
            history: VecDeque::new(),
            tab: match std::env::args().nth(1).as_deref() {
                Some("registers") => Tab::Registers,
                Some("sleep") => Tab::Sleep,
                Some("settings") => Tab::Settings,
                _ => Tab::Overview,
            },
            secs: 2,
            paused: false,
            follow_focus: true,
            error: None,
            regs: None,
            filter: String::new(),
            settings: data::settings(),
            permanent: data::permanent(),
            awake_usb: data::awake_usb(),
            checks: data::sleep_checks(),
            sleeping: None,
            slept: None,
            notice: None,
        }
    }

    fn pump(&mut self, ctx: &egui::Context) {
        if let Some(e) = self.link.asks.try_iter().flatten().last() {
            self.show_error(e);
        }
        if let Some(r) = self.sleeping.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.sleeping = None;
            self.slept = Some(r);
            self.checks = data::sleep_checks();
        }
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let run = !self.paused && (focused || !self.follow_focus) && self.error.is_none() && self.sleeping.is_none();
        if !run {
            self.stream = None;
            self.last = None; // a gap must not become one long sample
            return;
        }
        if self.stream.is_none() {
            let c = ctx.clone();
            match data::start(self.secs, move || c.request_repaint()) {
                Ok(s) => self.stream = Some(s),
                Err(e) => self.error = Some(e),
            }
        }
        let events: Vec<_> = self.stream.iter().flat_map(|s| s.rx.try_iter()).collect();
        for e in events {
            match e {
                Event::Sample(v) => {
                    if let Some(f) = self.last.as_ref().and_then(|a| self.decoder.frame(a, &v)) {
                        self.history.push_back(f);
                        self.history.truncate_front(HISTORY);
                    }
                    self.last = Some(v);
                    self.awake_usb = data::awake_usb();
                    self.settings = data::settings(); // the tray can change them
                }
                Event::Ended(why) => {
                    self.stream = None;
                    self.error = Some(explain(&why));
                }
            }
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Lunar Lake Monitor").font(strong(19.0)));
            ui.add_space(20.0);
            for (t, n) in [(Tab::Overview, "Overview"), (Tab::Registers, "Registers"), (Tab::Sleep, "Sleep"), (Tab::Settings, "Settings")] {
                if ui.add(egui::Button::new(n).selected(self.tab == t).min_size(vec2(88.0, 30.0))).clicked() {
                    self.tab = t;
                    self.permanent = data::permanent();
                    self.settings = data::settings();
                    self.checks = data::sleep_checks();
                }
            }
            if self.stream.is_none() && self.error.is_none() && self.sleeping.is_none() {
                ui.label(RichText::new("Paused").color(MOON)).on_hover_text(if self.paused { "Select Resume to continue" } else { "Select this window to continue" });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(if self.paused { "Resume" } else { "Pause" }).clicked() {
                    self.paused = !self.paused;
                }
                if self.link.tray {
                    let b = ui.add_enabled(self.sleeping.is_none(), egui::Button::new("To tray"));
                    if b.on_hover_text("Closes this window and stops the readings. The tray icon keeps the quick settings.").clicked() {
                        self.link.hide.set(true);
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                let before = self.secs;
                egui::ComboBox::from_id_salt("secs").selected_text(format!("Every {} s", self.secs)).width(96.0).show_ui(ui, |ui| {
                    for s in [1, 2, 5, 10] {
                        ui.selectable_value(&mut self.secs, s, format!("Every {s} s"));
                    }
                });
                if self.secs != before {
                    self.stream = None;
                    self.last = None;
                }
                ui.checkbox(&mut self.follow_focus, "Pause in background").on_hover_text("Each reading wakes the processor for a moment. With this option, the readings stop while you use another window.");
            });
        });
    }

    fn overview(&mut self, ui: &mut Ui) {
        if let Some(e) = &self.error {
            let mut retry = false;
            card(ui, |ui| {
                ui.label(RichText::new("No readings").font(strong(17.0)));
                ui.label(e);
                retry = ui.button("Try again").clicked();
            });
            if retry {
                self.error = None;
            }
            ui.add_space(12.0);
        }
        let now = self.history.back().cloned();
        let map_h = (ui.available_width() * 0.28).clamp(240.0, 400.0);
        pair(ui, 0.64, |ui, first| {
            card(ui, |ui| {
                if first {
                    floorplan(ui, now.as_ref(), map_h);
                } else {
                    ui.set_min_height(map_h + 84.0); // same height as the floorplan card
                    self.readings(ui, now.as_ref());
                }
            });
        });
        ui.add_space(14.0);
        pair(ui, 0.5, |ui, first| {
            card(ui, |ui| {
                if first {
                    self.chart(ui, "Processor power (lower is better)", "W", None, |f| f.soc_w);
                } else {
                    self.chart(ui, "Time in deep idle (higher is better)", "%", Some(100.0), |f| Some(f.pc[2]));
                }
            });
        });
        ui.add_space(20.0);
    }

    fn readings(&self, ui: &mut Ui, now: Option<&Frame>) {
        let w = |v: Option<f64>| v.map_or("no data".into(), |v| format!("{v:.2} W"));
        let f = now.cloned().unwrap_or_default();
        let s0 = f.s0ix.iter().filter(|x| x.1 > 0.05).max_by(|a, b| a.1.total_cmp(&b.1));
        let s0_name = |n: &str| match n { "S0i2.0" => "light", "S0i2.1" => "medium", "S0i2.2" => "deepest", _ => "other" };
        let discharging = data::read("/sys/class/power_supply/BAT0/status").as_deref() == Some("Discharging");
        let laptop = if discharging { w(f.battery_w) } else { "on charger".into() };
        let max_ghz = f.core_ghz.iter().copied().fold(0.0, f64::max);
        let rows = [
            ("Processor", w(f.soc_w), "The complete chip (SoC): cores, graphics and controllers"),
            ("CPU cores only", w(f.core_w), "This is a part of the processor power"),
            ("Memory", w(f.dram_w), "The memory is in the same package as the processor"),
            ("Whole laptop", laptop, "From the battery sensor, including the screen. It works only without the charger and reacts slowly"),
            ("Fastest core", if max_ghz > 0.0 { format!("{max_ghz:.1} GHz") } else { "no data".into() }, "Clock of the fastest core at the last reading"),
            ("Processor idle", if now.is_some() { format!("{:.0} %", f.pc.iter().sum::<f64>()) } else { "no data".into() }, "Time in any idle state: light (PC2), medium (PC6) or deep (PC10)"),
            ("Chipset idle", s0.map_or(if now.is_some() { "never" } else { "no data" }.into(), |x| format!("{}, {:.0} %", s0_name(&x.0), x.1)), "Ports and controllers also rest in deep idle. Light is S0i2.0, medium is S0i2.1, deepest is S0i2.2"),
        ];
        ui.label(RichText::new("Power use now").font(strong(16.0)));
        ui.add_space(4.0);
        for (i, (n, v, help)) in rows.into_iter().enumerate() {
            row(ui, n, &v, i == 0).on_hover_text(help);
        }
        ui.add_space(8.0);
        if self.awake_usb.is_empty() {
            ui.label(RichText::new("All USB devices are asleep. This is good.").color(MUTED));
        } else {
            ui.label(RichText::new(format!("Awake USB device: {}. It prevents the deepest chipset idle state.", self.awake_usb.join(", "))).color(MOON));
        }
    }

    fn chart(&self, ui: &mut Ui, title: &str, unit: &'static str, top: Option<f64>, get: fn(&Frame) -> Option<f64>) {
        let end = self.history.back().map_or(0.0, |f| f.t);
        let pts: Vec<[f64; 2]> = self.history.iter().filter_map(|f| Some([f.t - end, get(f)?])).collect();
        ui.label(RichText::new(title).font(strong(16.0)));
        let fmt = move |x: f64| format!("{:.0} s ago", -x);
        let mut p = Plot::new(title.to_owned())
            .height(150.0)
            .allow_zoom(false)
            .allow_drag(false)
            .allow_scroll(false)
            .show_background(false)
            .show_grid([false, true])
            .include_y(0.0)
            .include_y(1.0)
            .y_axis_min_width(48.0)
            .include_x(-60.0)
            .include_x(0.0)
            .set_margin_fraction(vec2(0.01, 0.06))
            .cursor_color(glass(90))
            .grid_color(glass(50))
            .x_axis_formatter(move |m, _| if m.value > -0.5 { "now".into() } else { format!("{:.0} s", m.value) })
            .y_axis_formatter(move |m, _| format!("{} {unit}", m.value))
            .label_formatter(move |h| match h {
                HoverPosition::NearDataPoint { position, .. } => Some(format!("{:.2} {unit}\n{}", position.y, fmt(position.x))),
                _ => None,
            });
        if let Some(t) = top {
            p = p.include_y(t);
        }
        p.show(ui, |ui| ui.line(Line::new(title.to_owned(), PlotPoints::from(pts)).color(SERIES).width(2.0)));
    }

    fn registers(&mut self, ui: &mut Ui) {
        if self.regs.is_none() {
            self.regs = Some(data::run_helper(&["regs"]).map_err(|e| explain(&e)).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())));
        }
        card(ui, |ui| {
            ui.label(RichText::new("Internal settings and sensors of the processor, for experts. This page only reads them.").color(MUTED));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Search").desired_width(220.0));
                if ui.button("Read again").clicked() {
                    self.regs = None;
                }
            });
            ui.add_space(10.0);
            match &self.regs {
                None => {}
                Some(Err(e)) => {
                    ui.label(e);
                }
                Some(Ok(regs)) => {
                    let q = self.filter.to_lowercase();
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        egui::Grid::new("regs").num_columns(4).spacing(vec2(26.0, 11.0)).striped(true).show(ui, |ui| {
                            for h in ["Address", "Register", "Meaning", "Raw value"] {
                                ui.label(RichText::new(h).color(MUTED));
                            }
                            ui.end_row();
                            for (addr, name, decode) in registers::REGISTERS {
                                let key = format!("{addr:#x}");
                                let val = |i: usize| regs.get(&key).and_then(|v| v.get(i)?.as_ref()).and_then(|s| u64::from_str_radix(s, 16).ok());
                                let (p, e) = (val(0), val(1));
                                let text = match (p, e) {
                                    (Some(p), Some(e)) if decode(p) != decode(e) => format!("P-core: {}\nLP-E core: {}", decode(p), decode(e)),
                                    (Some(p), _) => decode(p),
                                    _ => "Not available".into(),
                                };
                                if !q.is_empty() && !format!("{key} {name} {text}").to_lowercase().contains(&q) {
                                    continue;
                                }
                                ui.label(&key);
                                ui.label(RichText::new(*name).font(strong(14.5)));
                                ui.label(text);
                                ui.label(RichText::new(p.map_or(String::new(), |p| format!("{p:#x}"))).color(MUTED));
                                ui.end_row();
                            }
                        });
                    });
                }
            }
        });
    }

    fn sleep(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.label(RichText::new("Sleep settings").font(strong(17.0)));
            ui.add_space(6.0);
            egui::Grid::new("checks").num_columns(2).spacing([36.0, 12.0]).show(ui, |ui| {
                for (name, good, state) in &self.checks {
                    ui.label(RichText::new(*name).color(MUTED));
                    ui.label(RichText::new(state).color(if *good { TEXT } else { MOON }));
                    ui.end_row();
                }
            });
        });
        ui.add_space(14.0);
        let mut secs = None;
        card(ui, |ui| {
            ui.label(RichText::new("Sleep test").font(strong(17.0)));
            ui.label("The computer sleeps and then wakes by itself. Save your work and disconnect the charger first. Do not touch the computer during the test.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (s, name, help) in [(60, "Test sleep for 1 minute", "Shows if the SoC reaches its deep sleep state"), (1800, "Measure power for 30 minutes", "Also shows the battery use")] {
                    if ui.add_enabled(self.sleeping.is_none(), egui::Button::new(name).min_size(vec2(0.0, 32.0))).on_hover_text(help).clicked() {
                        secs = Some(s);
                    }
                }
            });
            ui.add_space(8.0);
            match (&self.sleeping, &self.slept) {
                (Some(_), _) => drop(ui.label(RichText::new("Test in progress. The result appears here after the computer wakes.").color(MOON))),
                (_, Some(Err(e))) => drop(ui.label(RichText::new(explain(e)).color(MOON))),
                (_, Some(Ok(report))) => {
                    // the last line is the conclusion
                    let (facts, verdict) = report.rsplit_once('\n').unwrap_or(("", report));
                    ui.label(RichText::new(verdict).font(strong(15.0)));
                    ui.label(RichText::new(facts).color(MUTED));
                }
                _ => {}
            }
        });
        if let Some(s) = secs {
            let c = ui.ctx().clone();
            self.slept = None;
            self.sleeping = Some(data::sleep_test(s, move || c.request_repaint()));
        }
    }

    fn set_best(&mut self) {
        // without an error, the page header shows the result
        self.notice = set_best(&self.settings).err().map(|e| (false, explain(&e)));
        self.settings = data::settings();
    }

    /// Shows why a change from the tray failed.
    fn show_error(&mut self, e: String) {
        self.tab = Tab::Settings;
        self.notice = Some((false, e));
    }

    fn set(&mut self, knob: &str, value: &str) {
        self.notice = Some(match data::run_helper(&["set", knob, value]) {
            Ok(_) => (true, "Changed. The setting stays until the next restart.".into()),
            Err(e) => (false, format!("The setting did not change. {}", explain(&e))),
        });
        self.settings = data::settings();
    }

    fn settings(&mut self, ui: &mut Ui) {
        let mut change: Option<(&str, String)> = None;
        card(ui, |ui| {
            let best = BEST.iter().all(|(k, v)| self.settings.get(k).is_none_or(|c| c == v));
            ui.horizontal(|ui| {
                if ui.add_enabled(!best, egui::Button::new("Set recommended values")).clicked() {
                    change = Some(("best", String::new()));
                }
                if ui.button("Cancel all changes").clicked() {
                    change = Some(("restore", String::new()));
                }
                ui.label(if best { "The recommended values are set." } else { "Changes apply immediately and end at the next restart." });
            });
            if let Some((ok, n)) = &self.notice {
                ui.label(RichText::new(n).color(if *ok { TEXT } else { MOON }));
            }
            ui.add_space(8.0);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let s = &self.settings;
                for (knob, name, help, options) in knobs(s) {
                    let cur = s.get(knob).cloned();
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(vec2((ui.available_width() * 0.5).max(260.0), 44.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(RichText::new(name).font(strong(15.0)));
                            ui.label(RichText::new(help).color(MUTED));
                        });
                        for (v, label) in &options {
                            let on = cur.as_deref() == Some(v);
                            if ui.add(egui::Button::new(*label).selected(on).min_size(vec2(46.0, 30.0))).clicked() && !on {
                                change = Some((knob, (*v).to_owned()));
                            }
                        }
                        if let Some((_, b)) = BEST.iter().find(|b| b.0 == knob)
                            && cur.as_deref().is_some_and(|c| c != *b)
                        {
                            let label = options.iter().find(|o| o.0 == *b).map_or(*b, |o| o.1);
                            ui.label(RichText::new(format!("Recommended: {label}")).color(MOON));
                        }
                        match &cur {
                            None => drop(ui.label(RichText::new("Not available").color(MUTED))),
                            Some(c) if !options.iter().any(|o| o.0 == c) => drop(ui.label(RichText::new(format!("now {c}")).color(MUTED))),
                            _ => {}
                        }
                    });
                    ui.add_space(12.0);
                }
                ui.label(RichText::new("Keep settings after a restart").font(strong(16.0)));
                ui.label(RichText::new("The changes above end at the next restart. Copy a command and run it in a terminal to make a setting permanent.").color(MUTED));
                for (name, todo) in &self.permanent {
                    ui.horizontal(|ui| {
                        ui.label(*name);
                        match todo {
                            None => drop(ui.label(RichText::new("Done").color(MUTED))),
                            Some(cmd) => {
                                ui.label(RichText::new("Not permanent yet").color(MOON));
                                if ui.button("Copy").on_hover_text(cmd).clicked() {
                                    ui.ctx().copy_text(cmd.clone());
                                }
                            }
                        }
                    });
                }
            });
        });
        match change {
            Some(("best", _)) => self.set_best(),
            Some(("restore", _)) => {
                self.notice = Some(match data::run_helper(&["restore"]) {
                    Ok(_) => (true, "All changes are cancelled.".into()),
                    Err(e) => (false, explain(&e)),
                });
                self.settings = data::settings();
            }
            Some((k, v)) => self.set(k, &v),
            None => {}
        }
    }
}

/// Tells the user how to correct a helper failure.
fn explain(e: &str) -> String {
    if e.contains("password") || e.contains("not found") || e.contains("not allowed") || e.contains("expired") {
        "The helper is not installed, or its 14-day permission expired. Run: sudo ./install.sh --lab".into()
    } else if e.starts_with("Restricted root helper") {
        "The installed helper is an old version. Run: sudo ./install.sh --lab".into()
    } else if e.is_empty() {
        "The helper stopped.".into()
    } else {
        e.into()
    }
}

trait TruncateFront {
    fn truncate_front(&mut self, max: usize);
}
impl<T> TruncateFront for VecDeque<T> {
    fn truncate_front(&mut self, max: usize) {
        while self.len() > max {
            self.pop_front();
        }
    }
}

fn row(ui: &mut Ui, name: &str, value: &str, lead: bool) -> egui::Response {
    let (r, p) = ui.allocate_painter(vec2(ui.available_width(), if lead { 40.0 } else { 29.0 }), Sense::hover());
    let (c, size) = (r.rect, if lead { 26.0 } else { 15.5 });
    p.text(c.left_center(), Align2::LEFT_CENTER, name, FontId::proportional(15.0), if lead { TEXT } else { MUTED });
    p.text(c.right_center(), Align2::RIGHT_CENTER, value, strong(size), TEXT);
    p.hline(c.x_range(), c.bottom(), Stroke::new(1.0, glass(18)));
    r
}

/// Headline and explanation for the overview.
fn summary(f: Option<&Frame>) -> (String, String) {
    let Some(f) = f else { return ("Waiting for the first reading".into(), "This takes a few seconds.".into()) };
    let (name, ms) = BLOCKS.iter().map(|b| (b.name, f.block(b.keys))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or(("", 0.0));
    let cause = if ms >= 5.0 { format!(" Main cause: {name}, active {:.0} % of the time.", (ms / 10.0).min(100.0)) } else { String::new() };
    let why = match f.pc[2] {
        x if x > 80.0 => "Very good. The processor uses almost no power between tasks.".into(),
        x if x > 5.0 => format!("It could save more power.{cause}"),
        _ => format!("The processor cannot save power now. This is normal while you work or play video.{cause}"),
    };
    (format!("Processor in deep idle {:.0} % of the time", f.pc[2]), why)
}

/// The chip layout. A block glows while it keeps the package awake.
fn floorplan(ui: &mut Ui, f: Option<&Frame>, height: f32) {
    let (head, why) = summary(f);
    ui.label(RichText::new(head).font(strong(20.0)));
    ui.label(why);
    ui.label(RichText::new("The map shows how often each part keeps the processor awake. Point at a part for details.").color(MUTED));
    ui.add_space(8.0);
    let (r, p) = ui.allocate_painter(vec2(ui.available_width(), height), Sense::hover());
    let at = |a: &[f32; 4]| {
        let s = vec2(r.rect.width() / 100.0, r.rect.height() / 60.0);
        Rect::from_min_max(r.rect.min + vec2(a[0], a[1]) * s, r.rect.min + vec2(a[2], a[3]) * s)
    };
    for b in BLOCKS {
        let rect = at(&b.at);
        let share = f.map(|f| (f.block(b.keys) / 1000.0).min(1.0) as f32);
        let lit = share.unwrap_or(0.0).sqrt(); // square root: small shares stay visible
        if lit > 0.05 {
            let glow = egui::Shadow { offset: [0, 0], blur: (30.0 * lit) as u8, spread: 1, color: MOON.gamma_multiply(0.45 * lit) };
            p.add(glow.as_shape(rect, CornerRadius::same(5)));
        }
        p.rect(rect, CornerRadius::same(5), glow_fill(lit), Stroke::new(1.0, glass(34)), StrokeKind::Inside);
        p.hline(rect.shrink(5.0).x_range(), rect.top() + 1.0, Stroke::new(1.0, glass(60)));
        let ink = if lit > 0.68 { Color32::from_rgb(0x1A, 0x22, 0x38) } else { TEXT };
        let state = match share {
            None => "no data".to_owned(),
            Some(s) if s < 0.005 => "0 %".to_owned(),
            Some(s) => format!("{:.0} %", s * 100.0),
        };
        let pad = vec2(11.0, 9.0);
        p.text(rect.min + pad, Align2::LEFT_TOP, b.name, strong(15.0), ink);
        if rect.height() > 58.0 {
            p.text(pos2(rect.left() + pad.x, rect.bottom() - pad.y), Align2::LEFT_BOTTOM, &state, FontId::proportional(20.0), ink);
        } else {
            p.text(pos2(rect.right() - pad.x, rect.top() + pad.y), Align2::RIGHT_TOP, &state, FontId::proportional(15.0), ink);
        }
        ui.interact(rect, r.id.with(b.name), Sense::hover()).on_hover_text(format!("{}\nKeeps the processor awake: {state} of the time", b.help));
    }
}

/// Two areas side by side, or one below the other in a narrow window.
fn pair(ui: &mut Ui, share: f32, mut add: impl FnMut(&mut Ui, bool)) {
    const GAP: f32 = 14.0;
    let w = ui.available_width();
    if w < 860.0 {
        add(ui, true);
        ui.add_space(GAP);
        return add(ui, false);
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for (first, part) in [(true, share), (false, 1.0 - share)] {
            ui.allocate_ui_with_layout(vec2((w - GAP) * part, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                add(ui, first);
            });
        }
    });
}

/// Glass panel: translucent fill, bright upper edge, soft shadow.
fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let shadow = egui::Shadow { offset: [0, 8], blur: 26, spread: 0, color: Color32::from_black_alpha(60) };
    let r = egui::Frame::new().fill(Color32::from_rgba_unmultiplied(0x8F, 0xA9, 0xDE, 30)).stroke(Stroke::new(1.0, glass(30))).corner_radius(14).inner_margin(16).shadow(shadow).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    let c = r.response.rect;
    ui.painter().hline(c.shrink(14.0).x_range(), c.top() + 0.5, Stroke::new(1.0, glass(95)));
}

fn backdrop(p: &egui::Painter, r: Rect) {
    let mut m = Mesh::default();
    for (pos, c) in [(r.left_top(), NIGHT_TOP), (r.right_top(), NIGHT_TOP), (r.right_bottom(), NIGHT_LOW), (r.left_bottom(), NIGHT_LOW)] {
        m.colored_vertex(pos, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
    // Moonlight behind the glass
    disc(p, r.left_top() + vec2(r.width() * 0.30, 40.0), r.width() * 0.42, Color32::from_rgb(0x7F, 0xA4, 0xE8).gamma_multiply(0.42));
    disc(p, r.right_bottom() - vec2(r.width() * 0.10, 60.0), r.width() * 0.34, Color32::from_rgb(0x6A, 0x7F, 0xD8).gamma_multiply(0.30));
}

fn disc(p: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    const N: u32 = 48;
    let mut m = Mesh::default();
    m.colored_vertex(c, color);
    for i in 0..N {
        m.colored_vertex(c + Vec2::angled(i as f32 / N as f32 * std::f32::consts::TAU) * radius, Color32::TRANSPARENT);
        m.add_triangle(0, 1 + i, 1 + (i + 1) % N);
    }
    p.add(Shape::mesh(m));
}

fn theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes, family) in [
        ("figtree", include_bytes!("../assets/Figtree-400.ttf").as_slice(), FontFamily::Proportional),
        ("figtree-strong", include_bytes!("../assets/Figtree-600.ttf").as_slice(), FontFamily::Name("strong".into())),
    ] {
        fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes).into());
        fonts.families.entry(family).or_default().insert(0, name.into());
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        for (t, size) in [(egui::TextStyle::Body, 14.5), (egui::TextStyle::Button, 14.5), (egui::TextStyle::Small, 13.0)] {
            s.text_styles.insert(t, FontId::proportional(size));
        }
        s.spacing.interact_size.y = 30.0;
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.item_spacing = vec2(8.0, 6.0);
        let v = &mut s.visuals;
        v.override_text_color = Some(TEXT);
        v.window_fill = Color32::from_rgb(0x24, 0x32, 0x54);
        v.extreme_bg_color = Color32::from_black_alpha(70);
        v.faint_bg_color = glass(8);
        v.selection.bg_fill = Color32::from_rgb(0x2F, 0x6F, 0xC4);
        v.selection.stroke = Stroke::new(1.5, TEXT);
        for (w, a) in [(&mut v.widgets.inactive, 22), (&mut v.widgets.hovered, 44), (&mut v.widgets.active, 60), (&mut v.widgets.open, 44)] {
            w.weak_bg_fill = glass(a);
            w.bg_fill = glass(a);
            w.corner_radius = CornerRadius::same(8);
            w.bg_stroke = Stroke::new(1.0, glass(a));
        }
    });
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.pump(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        backdrop(ui.painter(), ui.max_rect());
        egui::Frame::new().inner_margin(18).show(ui, |ui| {
            self.header(ui);
            ui.add_space(14.0);
            match self.tab {
                Tab::Overview => drop(egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.overview(ui))),
                Tab::Registers => self.registers(ui),
                Tab::Sleep => drop(egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.sleep(ui))),
                Tab::Settings => self.settings(ui),
            }
        });
    }
}

fn main() -> eframe::Result {
    let (tx, rx) = channel();
    let tray = tray::start(tx);
    let start_hidden = tray.is_some() && std::env::args().nth(1).as_deref() == Some("tray");
    let link = Link { asks: Rc::new(rx), hide: Rc::new(Cell::new(start_hidden)), tray: tray.is_some() };
    // Wayland cannot hide a window. Thus the window closes, and the tray opens a new one.
    loop {
        let mut error = None;
        if link.hide.replace(false) {
            link.asks.try_iter().for_each(drop);
            match link.asks.recv() {
                Ok(e) => error = e,
                Err(_) => return Ok(()),
            }
        }
        let viewport = egui::ViewportBuilder::default()
            .with_title("Lunar Lake Monitor")
            .with_app_id("lnl-monitor") // Wayland takes the icon from lnl-monitor.desktop
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../../etc/lnl-monitor.png")).unwrap_or_default())
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([620.0, 480.0]);
        let l = link.clone();
        let app = Box::new(move |cc: &eframe::CreationContext<'_>| {
            let mut a = App::new(cc, l);
            if let Some(e) = error {
                a.show_error(e);
            }
            Ok(Box::new(a) as Box<dyn eframe::App>)
        });
        eframe::run_native("lnl-monitor", eframe::NativeOptions { viewport, ..Default::default() }, app)?;
        if !link.hide.get() {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn icons_are_square_with_clear_corners() {
        let (size, rgba) = super::icon(2);
        assert_eq!((size, rgba.len()), (44, 44 * 44 * 4));
        assert_eq!((rgba[3], rgba[(22 * 44 + 22) * 4 + 3]), (0, 255)); // corner, center
        let app = eframe::icon_data::from_png_bytes(include_bytes!("../../etc/lnl-monitor.png")).unwrap();
        assert_eq!((app.width, app.height, app.rgba[3]), (256, 256, 0));
    }
}
