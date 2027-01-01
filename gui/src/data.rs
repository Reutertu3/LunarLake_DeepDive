//! Reads samples from the root helper (`lnl-lab stream`) and turns two samples into rates.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{BufRead, BufReader, Read},
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, channel},
};

const CPU: &str = "/sys/devices/system/cpu";
const RAPL: &str = "/sys/class/powercap/intel-rapl:0";

/// One telemetry field: region, 64-bit word, bit range, name.
struct Field {
    guid: &'static str,
    word: usize,
    lsb: u32,
    msb: u32,
    name: &'static str,
}

/// Rates between two samples, plus the state at the second one.
#[derive(Default, Clone)]
pub struct Frame {
    pub t: f64,
    pub soc_w: Option<f64>,
    pub core_w: Option<f64>,
    pub dram_w: Option<f64>,
    pub battery_w: Option<f64>,
    pub pc: [f64; 3], // PC2, PC6, PC10 in percent
    pub s0ix: Vec<(String, f64)>,
    /// Milliseconds per second that each block kept the package awake.
    pub blocked: Vec<(String, f64)>,
    pub wakes: Vec<(String, f64)>,
    pub rails: Vec<(&'static str, f64)>,
    pub core_ghz: Vec<f64>,
}

impl Frame {
    /// Largest blocking time of the counters whose name contains one of `keys`.
    pub fn block(&self, keys: &[&str]) -> f64 {
        let hit = |n: &str| keys.iter().any(|k| n.contains(k));
        self.blocked.iter().filter(|(n, _)| hit(n)).map(|(_, v)| *v).fold(0.0, f64::max)
    }
}

pub enum Event {
    Sample(Box<Value>),
    Ended(String),
}

/// Running helper process. Dropping it stops the sampling.
pub struct Stream {
    child: Child,
    pub rx: Receiver<Event>,
}

impl Drop for Stream {
    fn drop(&mut self) {
        // The helper runs as root and cannot be killed from here. It ends when it writes to the closed pipe.
        let _ = self.child.try_wait();
    }
}

fn helper(args: &[&str]) -> Command {
    // LNL_LAB_CMD replaces the helper in tests.
    let mut c = match std::env::var("LNL_LAB_CMD") {
        Ok(p) => Command::new(p),
        Err(_) => {
            let mut c = Command::new("sudo");
            c.args(["-n", "/usr/local/sbin/lnl-lab"]);
            c
        }
    };
    c.args(args).stdin(Stdio::null());
    c
}

pub fn run_helper(args: &[&str]) -> Result<String, String> {
    let o = helper(args).output().map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("The helper failed").to_owned())
    }
}

pub fn start(secs: u32, wake: impl Fn() + Send + 'static) -> Result<Stream, String> {
    let mut child = helper(&["stream", &secs.to_string()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let (out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str(&line) else { continue };
            if tx.send(Event::Sample(Box::new(v))).is_err() {
                return;
            }
            wake();
        }
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        let _ = tx.send(Event::Ended(s.lines().next().unwrap_or("").to_owned()));
        wake();
    });
    Ok(Stream { child, rx })
}

pub struct Decoder {
    fields: Vec<Field>,
}

impl Decoder {
    pub fn new() -> Self {
        let fields = include_str!("../assets/pmt.tsv")
            .lines()
            .filter_map(|l| {
                let mut p = l.split('\t');
                Some(Field {
                    guid: p.next()?,
                    word: p.next()?.parse().ok()?,
                    lsb: p.next()?.parse().ok()?,
                    msb: p.next()?.parse().ok()?,
                    name: p.next()?,
                })
            })
            .collect();
        Self { fields }
    }

    pub fn frame(&self, a: &Value, b: &Value) -> Option<Frame> {
        let t = b["t"].as_f64()?;
        let dt = t - a["t"].as_f64()?;
        if dt <= 0.0 {
            return None;
        }
        let file = |v: &Value, k: &str| v["files"][k].as_str().map(str::to_owned);
        let num = |v: &Value, k: &str| file(v, k)?.parse::<f64>().ok();
        let watts = |k: String| Some((num(b, &k)? - num(a, &k)?) / dt / 1e6).filter(|w| *w >= 0.0);
        let mut f = Frame {
            t,
            soc_w: watts(format!("{RAPL}/energy_uj")),
            core_w: watts(format!("{RAPL}:0/energy_uj")),
            dram_w: watts(format!("{RAPL}:2/energy_uj")),
            battery_w: num(b, "/sys/class/power_supply/BAT0/power_now").map(|w| w / 1e6),
            ..Default::default()
        };
        let msr = |v: &Value, k: &str| v["msr"][k].as_u64();
        let delta = |k: &str| Some(msr(b, k)?.wrapping_sub(msr(a, k)?) as f64);
        if let Some(tsc) = delta("0x10").filter(|x| *x > 0.0) {
            for (i, r) in ["0x60d", "0x3f9", "0x632"].iter().enumerate() {
                f.pc[i] = delta(r).unwrap_or(0.0) / tsc * 100.0;
            }
        }
        let sub = "/sys/kernel/debug/pmc_core/substate_residencies";
        if let (Some(x), Some(y)) = (file(a, sub), file(b, sub)) {
            let old = substates(&x);
            f.s0ix = substates(&y)
                .into_iter()
                .map(|(n, v)| (n.clone(), (v - old.get(&n).copied().unwrap_or(v)) / dt / 1e4))
                .collect();
        }
        let mut raw: HashMap<&str, (Vec<u8>, Vec<u8>)> = HashMap::new();
        for x in &self.fields {
            let (old, new) = raw.entry(x.guid).or_insert_with(|| (blob(a, x.guid), blob(b, x.guid)));
            let (Some(p), Some(q)) = (bits(old, x), bits(new, x)) else { continue };
            let width = x.msb - x.lsb + 1;
            let mask = if width == 64 { u64::MAX } else { (1 << width) - 1 };
            let rate = (q.wrapping_sub(p) & mask) as f64 / dt;
            if let Some(n) = x.name.strip_prefix("PREVENT_") {
                if rate > 0.0 && !n.contains("OTHER") {
                    f.blocked.push((n.to_owned(), rate));
                }
            } else if let Some(n) = x.name.strip_prefix("WAKE_REASON_") {
                if rate > 0.0 {
                    f.wakes.push((n.to_owned(), rate));
                }
            } else if let Some(n) = x.name.strip_prefix("VID_") {
                f.rails.push((n, if q == 0 { 0.0 } else { (49 + q) as f64 * 0.005 }));
            }
        }
        f.blocked.sort_by(|x, y| y.1.total_cmp(&x.1));
        f.wakes.sort_by(|x, y| y.1.total_cmp(&x.1));
        f.core_ghz = (0..8).filter_map(|c| read_num(&format!("{CPU}/cpu{c}/cpufreq/scaling_cur_freq"))).map(|k| k / 1e6).collect();
        Some(f)
    }
}

fn substates(s: &str) -> BTreeMap<String, f64> {
    s.lines()
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            Some((p.next().filter(|n| n.starts_with("S0i"))?.to_owned(), p.next()?.parse().ok()?))
        })
        .collect()
}

fn blob(v: &Value, guid: &str) -> Vec<u8> {
    v["pmt"][guid].as_str().and_then(|s| STANDARD.decode(s).ok()).unwrap_or_default()
}

fn bits(raw: &[u8], f: &Field) -> Option<u64> {
    let w = u64::from_le_bytes(raw.get(f.word * 8..f.word * 8 + 8)?.try_into().ok()?);
    let width = f.msb - f.lsb + 1;
    Some(if width == 64 { w } else { w >> f.lsb & ((1 << width) - 1) })
}

pub fn read(p: &str) -> Option<String> {
    fs::read_to_string(p).ok().map(|s| s.trim().to_owned())
}

pub fn read_num(p: &str) -> Option<f64> {
    read(p)?.parse().ok()
}

/// Current value of each setting, read without root.
pub fn settings() -> BTreeMap<&'static str, String> {
    let watts = |i: u32| read_num(&format!("/sys/class/powercap/intel-rapl-mmio:0/constraint_{i}_power_limit_uw")).map(|w| format!("{:.0}", w / 1e6));
    let aspm = read("/sys/module/pcie_aspm/parameters/policy").and_then(|s| Some(s.split_once('[')?.1.split_once(']')?.0.to_owned()));
    [
        ("epb", read(&format!("{CPU}/cpu0/power/energy_perf_bias"))),
        ("epp", read(&format!("{CPU}/cpu0/cpufreq/energy_performance_preference")).map(|s| epp_number(&s))),
        ("governor", read(&format!("{CPU}/cpuidle/current_governor"))),
        ("governors", read(&format!("{CPU}/cpuidle/available_governors"))),
        ("usb", builtin_usb()),
        ("lpe", read("/sys/devices/virtual/workqueue/cpumask").map(|m| if m == "f0" { "on" } else { "off" }.to_owned())),
        ("aspm", aspm),
        ("maxperf", read(&format!("{CPU}/intel_pstate/max_perf_pct"))),
        ("pl1", watts(0)),
        ("pl2", watts(1)),
    ]
    .into_iter()
    .filter_map(|(k, v)| Some((k, v?)))
    .collect()
}

/// "on" if a built-in USB device must not sleep.
fn builtin_usb() -> Option<String> {
    let dirs = fs::read_dir("/sys/bus/usb/devices").ok()?.flatten().map(|e| e.path().display().to_string());
    let fixed: Vec<_> = dirs.filter(|p| read(&format!("{p}/removable")).as_deref() == Some("fixed")).collect();
    let on = fixed.iter().any(|p| read(&format!("{p}/power/control")).as_deref() == Some("on"));
    (!fixed.is_empty()).then(|| if on { "on" } else { "auto" }.to_owned())
}

/// Permanent settings: name, and the command that is still necessary (None: done).
pub fn permanent() -> Vec<(&'static str, Option<String>)> {
    let rule = fs::exists("/etc/udev/rules.d/99-lnl-epb.rules").unwrap_or(false);
    let mut v = vec![("Idle saving (EPB 8)", (!rule).then(|| "sudo ./install.sh".to_owned()))];
    if fs::exists("/etc/tlp.conf").unwrap_or(false) {
        // TLP reads tlp.d in name order, then tlp.conf. The last value wins.
        let mut files: Vec<_> = fs::read_dir("/etc/tlp.d").into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "conf")).collect();
        files.sort();
        files.push("/etc/tlp.conf".into());
        let conf: String = files.iter().filter_map(|p| fs::read_to_string(p).ok()).map(|s| s + "\n").collect();
        let add = |line: String| format!("echo '{line}' | sudo tee -a /etc/tlp.conf && sudo tlp start");
        let epp = conf_value(&conf, "CPU_ENERGY_PERF_POLICY_ON_BAT");
        v.push(("Efficient mode on battery (TLP)", (epp != "power").then(|| add("CPU_ENERGY_PERF_POLICY_ON_BAT=power".into()))));
        let allow = conf_value(&conf, "USB_ALLOWLIST");
        let ids = input_usb();
        if !ids.is_empty() {
            let missing: Vec<_> = ids.iter().filter(|i| !allow.split_whitespace().any(|a| a == *i)).cloned().collect();
            let all = format!("{allow} {}", missing.join(" "));
            v.push(("Sleep of the built-in camera (TLP)", (!missing.is_empty()).then(|| add(format!("USB_ALLOWLIST=\"{}\"", all.trim())))));
        }
    }
    if ssd_keeps_power() {
        let set = read("/sys/module/nvme/parameters/noacpi").as_deref() == Some("Y");
        v.push(("Low-power SSD sleep (kernel parameter for the boot loader, test it first: refer to README)", (!set).then(|| "nvme.noacpi=1".to_owned())));
    }
    v
}

/// True if the firmware has no power switch for the port of an NVMe SSD. A shutdown for sleep then does not remove its power.
fn ssd_keeps_power() -> bool {
    let ssds = fs::read_dir("/sys/class/nvme").into_iter().flatten().flatten();
    ssds.filter_map(|e| fs::canonicalize(e.path().join("device")).ok()).any(|d| {
        d.parent().is_some_and(|port| port.join("firmware_node").exists() && !port.join("firmware_node/power_resources_D3hot").exists())
    })
}

/// Sleep settings: name, true if it is good, state.
pub fn sleep_checks() -> Vec<(&'static str, bool, String)> {
    let kind = read("/sys/power/mem_sleep").unwrap_or_default();
    let disk = read("/sys/power/disk").unwrap_or_default();
    let ssd = match (ssd_keeps_power(), read("/sys/module/nvme/parameters/noacpi").as_deref() == Some("Y")) {
        (false, _) => (true, "No problem found"),
        (true, true) => (true, "Low (nvme.noacpi=1 is set)"),
        (true, false) => (false, "Possibly high: test nvme.noacpi=1 (refer to README)"),
    };
    let hibernation = if disk.is_empty() || disk.contains("[disabled]") {
        (false, "Blocked by a program with secret memory, or by the kernel")
    } else if read("/proc/swaps").is_none_or(|s| s.lines().count() < 2) {
        (false, "Not available: no swap space")
    } else if read("/sys/power/resume").is_none_or(|r| r == "0:0") {
        (false, "Not available: no resume device")
    } else {
        (true, "Available")
    };
    let conf = Command::new("systemd-analyze").args(["cat-config", "systemd/sleep.conf"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    let delay = conf_value(&conf.unwrap_or_default(), "HibernateDelaySec");
    let count = |f: &str| read_num(&format!("/sys/power/suspend_stats/{f}")).unwrap_or(0.0);
    vec![
        ("Sleep type", kind.contains("[s2idle]"), if kind.contains("[s2idle]") { "s2idle, normal for Lunar Lake".into() } else { format!("Not s2idle: {kind}") }),
        ("SSD power during sleep", ssd.0, ssd.1.into()),
        ("Hibernation (power off, session saved)", hibernation.0, hibernation.1.into()),
        ("Change from sleep to hibernation", !delay.is_empty(), if delay.is_empty() { "Only when the battery is almost empty".into() } else { format!("After {delay}") }),
        ("Sleeps since the last start", count("fail") == 0.0, format!("{} ({} failed)", count("success"), count("fail"))),
    ]
}

/// Suspends the computer for `secs` with tools/sleep.py and sends its report.
pub fn sleep_test(secs: u32, wake: impl Fn() + Send + 'static) -> Receiver<Result<String, String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let run = Command::new("python3").args(["-B", "-c", include_str!("../../tools/sleep.py"), &secs.to_string()]).stdin(Stdio::null()).output();
        let _ = tx.send(match run {
            Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned()),
            // The first line has the reason. A Python traceback has it in the last line.
            Ok(o) => Err({
                let e = String::from_utf8_lossy(&o.stderr);
                let line = if e.starts_with("Traceback") { e.lines().last() } else { e.lines().next() };
                line.unwrap_or("The sleep test failed").to_owned()
            }),
            Err(e) => Err(format!("python3 did not start: {e}")),
        });
        wake();
    });
    rx
}

fn conf_value(conf: &str, key: &str) -> String {
    let last = conf.lines().rev().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='));
    last.unwrap_or("").split('#').next().unwrap_or("").trim().trim_matches('"').to_owned()
}

/// Built-in USB devices with an input interface. TLP keeps them awake.
fn input_usb() -> Vec<String> {
    let entries = || fs::read_dir("/sys/bus/usb/devices").into_iter().flatten().flatten().map(|e| e.path().display().to_string());
    let mut ids: Vec<_> = entries()
        .filter(|p| read(&format!("{p}/bInterfaceClass")).as_deref() == Some("03"))
        .filter_map(|p| {
            let dev = p.rsplit_once(':')?.0.to_owned();
            (read(&format!("{dev}/removable"))? == "fixed").then_some(())?;
            Some(format!("{}:{}", read(&format!("{dev}/idVendor"))?, read(&format!("{dev}/idProduct"))?))
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

fn epp_number(s: &str) -> String {
    match s {
        "performance" => "0",
        "balance_performance" => "128",
        "balance_power" => "192",
        "power" => "255",
        n => n,
    }
    .to_owned()
}

/// USB devices that keep the USB controller awake. The deepest S0ix states need it off.
pub fn awake_usb() -> Vec<String> {
    let Ok(dir) = fs::read_dir("/sys/bus/usb/devices") else { return vec![] };
    let mut v: Vec<_> = dir
        .flatten()
        .filter_map(|e| {
            let p = e.path().display().to_string();
            let active = read(&format!("{p}/power/runtime_status"))? == "active" && read(&format!("{p}/bDeviceClass")).is_some();
            let id = format!("{}:{}", read(&format!("{p}/idVendor"))?, read(&format!("{p}/idProduct"))?);
            (active && !id.starts_with("1d6b")).then(|| format!("{} ({id})", read(&format!("{p}/product")).unwrap_or("USB device".into())))
        })
        .collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn last_conf_value_wins() {
        let c = "#USB_ALLOWLIST=\"1:1\"\nUSB_ALLOWLIST=\"2:2\"\nUSB_ALLOWLIST=\"3:3 4:4\" # x\nUSB_ALLOWLIST_X=5\n";
        assert_eq!(conf_value(c, "USB_ALLOWLIST"), "3:3 4:4");
        assert_eq!(conf_value(c, "CPU"), "");
    }

    #[test]
    fn decodes_rates_and_wraparound() {
        let e = |r: &[u8]| STANDARD.encode(r);
        let (mut x, mut y) = (vec![0u8; 744], vec![0u8; 744]);
        x[44..48].copy_from_slice(&(u32::MAX - 9).to_le_bytes()); // word 5, high half: PKGC6_GT
        y[44..48].copy_from_slice(&90u32.to_le_bytes());
        let s = |t: f64, r: &[u8], uj: &str, pc: u64| {
            json!({"t": t, "pmt": {"0x3072105": e(r)}, "msr": {"0x10": t as u64 * 1000, "0x632": pc},
                   "files": {"/sys/class/powercap/intel-rapl:0/energy_uj": uj, "/sys/kernel/debug/pmc_core/substate_residencies": format!("pmc0 Substate Residency\n S0i2.0 {pc}")}})
        };
        let f = Decoder::new().frame(&s(1.0, &x, "1000000", 0), &s(3.0, &y, "4000000", 1000)).unwrap();
        assert_eq!(f.soc_w, Some(1.5));
        assert_eq!(f.blocked, vec![("PKGC6_GT".to_owned(), 50.0)]);
        assert_eq!(f.pc[2], 50.0);
        assert_eq!(f.block(&["GT"]), 50.0);
        assert_eq!(f.s0ix, vec![("S0i2.0".to_owned(), 0.05)]);
    }

    #[test]
    fn missing_data_does_not_panic() {
        let f = Decoder::new().frame(&json!({"t": 1.0}), &json!({"t": 2.0})).unwrap();
        assert!(f.soc_w.is_none() && f.blocked.is_empty());
        assert!(Decoder::new().frame(&json!({"t": 2.0}), &json!({"t": 2.0})).is_none());
    }
}
