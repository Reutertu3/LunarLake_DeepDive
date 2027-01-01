//! Known registers: address, name and a decoder that returns plain text.
type Decode = fn(u64) -> String;

fn b(v: u64, bit: u32) -> bool {
    v >> bit & 1 == 1
}
fn f(v: u64, lo: u32, hi: u32) -> u64 {
    v >> lo & ((1 << (hi - lo + 1)) - 1)
}
fn yes(x: bool, on: &str, off: &str) -> String {
    if x { on } else { off }.to_owned()
}
fn ratios(v: u64) -> String {
    let r: Vec<_> = (0..8).map(|i| format!("{:.1}", f(v, i * 8, i * 8 + 7) as f64 / 10.0)).collect();
    format!("{} GHz for 1 to 8 active cores", r.join(", "))
}
fn power_limits(v: u64) -> String {
    let w = |lo| f(v, lo, lo + 14) as f64 / 8.0;
    format!("Long-term {} W, short-term {} W, {}", w(0), w(32), yes(b(v, 63), "locked", "not locked"))
}

pub const REGISTERS: &[(u32, &str, Decode)] = &[
    (0x1b0, "Energy performance bias (EPB)", |v| format!("{} (0 is performance, 15 is maximum saving)", f(v, 0, 3))),
    (0x774, "Clock request (HWP)", |v| {
        format!("Performance level {} to {}, energy preference {}", f(v, 0, 7), f(v, 8, 15), f(v, 24, 31))
    }),
    (0x771, "Possible performance levels (HWP)", |v| {
        format!("Highest {}, guaranteed {}, efficient {}, lowest {}", f(v, 0, 7), f(v, 8, 15), f(v, 16, 23), f(v, 24, 31))
    }),
    (0xe2, "Deepest idle state", |v| {
        let limit = match f(v, 0, 3) { 0 => "C0/C1", 1 => "C2", 2 => "C3", 3 => "C6", 8 => "C10", _ => "unknown" };
        format!("{limit}, {}, C1 demotion {}", yes(b(v, 15), "locked", "not locked"), yes(b(v, 26), "on", "off"))
    }),
    (0x610, "Package power limits", power_limits),
    (0x65c, "Platform power limits", power_limits),
    (0x601, "Peak power limit (PL4)", |v| format!("{} W, {}", f(v, 0, 12) as f64 / 8.0, yes(b(v, 31), "locked", "not locked"))),
    (0x614, "Package power information", |v| format!("Base power {} W", f(v, 0, 14) as f64 / 8.0)),
    (0x620, "Fabric clock limits (connects the parts)", |v| format!("{:.1} to {:.1} GHz", f(v, 8, 14) as f64 / 10.0, f(v, 0, 6) as f64 / 10.0)),
    (0x621, "Fabric clock now", |v| format!("{:.1} GHz", f(v, 0, 6) as f64 / 10.0)),
    (0x198, "Core performance now", |v| format!("Ratio {}, core voltage {:.3} V", f(v, 8, 15), f(v, 32, 47) as f64 / 8192.0)),
    (0x1a2, "Temperature target", |v| format!("Throttles at {} °C", f(v, 16, 23).saturating_sub(f(v, 24, 29)))),
    (0x19c, "Core temperature", |v| format!("{} °C below the throttle point", f(v, 16, 22))),
    (0x1b1, "Package temperature", |v| format!("{} °C below the throttle point", f(v, 16, 22))),
    (0x194, "Overclocking lock", |v| yes(b(v, 20), "Locked until reset", "Not locked")),
    (0x195, "Undervolt protection", |v| yes(b(v, 1), "On. The CPU ignores voltage offsets", "Off")),
    (0x150, "Voltage control (mailbox)", |v| format!("Last reply 0x{v:x}")),
    (0x1fc, "Power control", |v| {
        format!("C1E {}, efficient turbo {}, race to halt {}", yes(b(v, 1), "on", "off"), yes(b(v, 19), "off", "on"), yes(b(v, 20), "off", "on"))
    }),
    (0x1ad, "P-core turbo clocks", ratios),
    (0x650, "LP-E core turbo clocks", ratios),
    (0x648, "Base ratio", |v| format!("{:.1} GHz", f(v, 0, 7) as f64 / 10.0)),
    (0x34, "System management interrupts", |v| format!("{} since start", f(v, 0, 31))),
    (0x1b2, "Temperature notifications", |v| format!("Scheduler hints (HFI) {}", yes(b(v, 25), "on", "off"))),
    (0x773, "Clock notifications (HWP)", |v| format!("Active notifications: code 0x{v:x}")),
    (0x64f, "Reason for a speed limit", |v| {
        let now = f(v, 0, 15);
        if now == 0 { "No limit is active".into() } else { format!("The processor is limited now: code 0x{now:04x}") }
    }),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_recorded_values() {
        let d = |r: u32, v: u64| REGISTERS.iter().find(|x| x.0 == r).unwrap().2(v);
        assert_eq!(d(0xe2, 0x74008008), "C10, locked, C1 demotion on");
        assert_eq!(d(0x610, 0x0000812800dd8128), "Long-term 37 W, short-term 37 W, not locked");
        assert_eq!(d(0x601, 0x2f8), "95 W, not locked");
        assert_eq!(d(0x620, 0x42e), "0.4 to 4.6 GHz");
        assert_eq!(d(0x1a2, 0x640000), "Throttles at 100 °C");
        assert_eq!(d(0x194, 0x110000), "Locked until reset");
        assert!(d(0x195, 6).starts_with("On"));
    }
}
