Lunar Lake Monitor shows what keeps an Intel Core Ultra 200V processor awake, and changes its power settings temporarily.

**Use 0.2.1, not 0.2.0.** The package of 0.2.0 has no icon file, and its installer stops with an error.

## New

- **Tray icon:** *To tray* closes the window and stops the readings. Right-click the icon for the quick power settings: low-power cores only, EPP, power limits and maximum clock.
- **Sleep page:** checks the sleep settings of the computer, and measures the battery use during a sleep of 1 or 30 minutes.
- **Clearer overview:** shows how good the idle state is, and which part of the processor keeps it awake.
- **Plain language:** each setting has a short description of what it does.
- **Menu entry and icon:** `install.sh --lab` now also installs the program. You can start it from the application menu.
- **New guide:** [Sleep, then hibernate](https://github.com/Reutertu3/LunarLake_DeepDive/blob/main/docs/hibernate.md)

## Corrected

- The sleep test cancels its wake alarm after an error.
- The wake log shows hibernation correctly.

## Install or update

Download `lnl-monitor-v0.2.1-x86_64.tar.gz`, then:

```sh
tar xf lnl-monitor-v0.2.1-x86_64.tar.gz && cd lnl-monitor-v0.2.1-x86_64/
sudo ./install.sh --lab
```

This sets EPB 8 now and at each boot, and gives your user permission for the root helper for 14 days. `sudo ./uninstall.sh` removes everything.

**You need:** an x86-64 distribution with glibc 2.36 or later, udev, Python 3, sudo, and a Wayland or X11 desktop. GNOME needs an extension for tray icons, for example AppIndicator.

Tested on one computer: ThinkPad T14s Gen 6, Core Ultra 7 258V.
