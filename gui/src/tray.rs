//! Tray entry with quick settings. It reads the settings only when its menu opens.
use crate::{data, explain, icon, knobs, set_best};
use ksni::{
    Icon, MenuItem, ToolTip,
    blocking::{Handle, TrayMethods},
    menu::{CheckmarkItem, RadioGroup, RadioItem, StandardItem, Submenu},
};
use std::sync::mpsc::Sender;

/// Settings in the menu, in this order.
const QUICK: [&str; 5] = ["lpe", "epp", "pl2", "pl1", "maxperf"];

pub struct Tray(Sender<Option<String>>);

/// None if the desktop has no tray.
pub fn start(tx: Sender<Option<String>>) -> Option<Handle<Tray>> {
    Tray(tx).spawn().ok()
}

impl Tray {
    /// Opens the window with the reason if a change failed.
    fn check(&self, r: Result<(), String>) {
        if let Err(e) = r {
            let _ = self.0.send(Some(explain(&e)));
        }
    }
    fn set(&self, knob: &str, value: &str) {
        self.check(data::run_helper(&["set", knob, value]).map(drop));
    }
}

fn item(label: &str, run: impl Fn(&mut Tray) + Send + 'static) -> MenuItem<Tray> {
    StandardItem { label: label.into(), activate: Box::new(move |t: &mut Tray, _| run(t)), ..Default::default() }.into()
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "lnl-monitor".into()
    }
    fn title(&self) -> String {
        "Lunar Lake Monitor".into()
    }
    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: "Lunar Lake Monitor".into(), description: "Click to open. Right-click for quick settings.".into(), ..Default::default() }
    }
    fn icon_pixmap(&self) -> Vec<Icon> {
        let argb = |n| {
            let (size, mut data) = icon(include_str!("../assets/tray.txt"), n);
            data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.rotate_right(1)); // RGBA to ARGB
            Icon { width: size as i32, height: size as i32, data }
        };
        vec![argb(1), argb(2), argb(3)]
    }
    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        let _ = self.0.send(None);
    }
    /// With this function, the library makes a new menu each time it opens.
    fn menu_about_to_show(&mut self) {}

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let now = data::settings();
        let all = knobs(&now);
        let mut menu: Vec<MenuItem<Self>> = vec![];
        for (knob, name, _, options) in QUICK.iter().filter_map(|q| all.iter().find(|k| k.0 == *q)) {
            let knob = *knob;
            let Some(cur) = now.get(knob) else { continue };
            if options.iter().any(|o| o.0 == "off") {
                let on = cur == "on";
                let run = move |t: &mut Tray, _| t.set(knob, if on { "off" } else { "on" });
                menu.push(CheckmarkItem { label: (*name).into(), checked: on, activate: Box::new(run), ..Default::default() }.into());
                continue;
            }
            let values: Vec<String> = options.iter().map(|o| o.0.to_owned()).collect();
            let group = RadioGroup {
                selected: values.iter().position(|v| v == cur).unwrap_or(usize::MAX), // no mark for another value
                select: Box::new(move |t: &mut Tray, i, _| t.set(knob, &values[i])),
                options: options.iter().map(|o| RadioItem { label: o.1.into(), ..Default::default() }).collect(),
            };
            menu.push(Submenu { label: (*name).into(), submenu: vec![group.into()], ..Default::default() }.into());
        }
        menu.extend([
            MenuItem::Separator,
            item("Set recommended values", |t| t.check(set_best(&data::settings()))),
            item("Cancel all changes", |t| t.check(data::run_helper(&["restore"]).map(drop))),
            MenuItem::Separator,
            item("Open Lunar Lake Monitor", |t| drop(t.0.send(None))),
            item("Quit", |_| std::process::exit(0)),
        ]);
        menu
    }
}
