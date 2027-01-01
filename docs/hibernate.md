# Sleep, then hibernate

The computer sleeps first and wakes quickly. After 2 hours, it hibernates and uses almost no power.

![Battery use of sleep only, and of sleep with hibernation after 2 hours](hibernate.svg)

Tested on one computer: Arch Linux, existing ext4 swap file, systemd-boot, mkinitcpio, KDE Plasma. Steps with *(not tested)* come from manuals.

> [!CAUTION]
> - Hibernation writes the memory to the disk. Without disk encryption, a person with the disk can read this data.
> - Do not start another system that uses the same disks while the computer hibernates. This [can destroy your data](https://docs.kernel.org/power/swsusp.html).

## 1. Check the computer

```sh
cat /sys/power/state     # must contain "disk"
cat /sys/power/disk      # must not show "[disabled]"
swapon --show            # zram does not count, it is in the memory
free -h
```

You need swap space on a disk. Use the size of the memory. If you have a sufficient swap space, continue with step 3.

## 2. Make a swap file

**ext4** *(not tested)*, example for 32 GB of memory:

```sh
sudo install -m 600 /dev/null /swapfile
sudo fallocate -l 32G /swapfile
sudo mkswap /swapfile
sudo swapon /swapfile
echo '/swapfile none swap defaults 0 0' | sudo tee -a /etc/fstab
```

**Btrfs** *(not tested)*: make the file with `sudo btrfs filesystem mkswapfile --size 32G /swapfile`. Then do the last two commands above.
Btrfs [cannot make a snapshot](https://btrfs.readthedocs.io/en/latest/Swapfile.html) of a subvolume with an active swap file. Use a separate subvolume.

## 3. Find the location

| Swap | `resume=` | `resume_offset=` |
|---|---|---|
| File on ext4 | `findmnt -no UUID -T /swapfile` | `sudo filefrag -v /swapfile \| awk '$1 == "0:" {print $4 + 0}'` |
| File on Btrfs *(not tested)* | `findmnt -no UUID -T /swapfile` | `sudo btrfs inspect-internal map-swapfile -r /swapfile` |
| Partition *(not tested)* | `lsblk -no UUID /dev/PARTITION` | Not necessary |

If you make the swap file again, its offset changes. Then do steps 3 to 5 again.

## 4. Set the kernel parameters

Add the two values to the kernel command line:

```
resume=UUID=YOUR-UUID resume_offset=YOUR-OFFSET
```

| Boot loader | File | Then |
|---|---|---|
| systemd-boot | `options` line in `/boot/loader/entries/*.conf` | |
| GRUB *(not tested)* | `GRUB_CMDLINE_LINUX_DEFAULT` in `/etc/default/grub` | `sudo grub-mkconfig -o /boot/grub/grub.cfg`, on Debian and Ubuntu `sudo update-grub` |

## 5. Prepare the initramfs

| Tool | Change | Then |
|---|---|---|
| mkinitcpio with the `udev` hook | Add `resume` to `HOOKS` in `/etc/mkinitcpio.conf`, after `udev`, `block`, `encrypt` and `lvm2` | `sudo mkinitcpio -P` |
| mkinitcpio with the `systemd` hook *(not tested)* | None | |
| dracut *(not tested)* | `add_dracutmodules+=" resume "` in `/etc/dracut.conf.d/resume.conf` | `sudo dracut -f` |
| initramfs-tools *(not tested)* | `RESUME=UUID=YOUR-UUID` in `/etc/initramfs-tools/conf.d/resume` | `sudo update-initramfs -u` |

## 6. Test hibernation

1. Restart the computer.
2. Make sure that `cat /sys/power/resume` does not show `0:0`, and that `cat /sys/power/resume_offset` shows your offset.
3. Save your work. Open a program that you can recognize later.
4. Run `systemctl hibernate`. The computer turns off.
5. Start the computer. The program must be open.

Continue only if this operates correctly.

## 7. Set the time

```ini
# /etc/systemd/sleep.conf.d/hibernate.conf
[Sleep]
HibernateDelaySec=2h
HibernateOnACPower=no
```

With `HibernateOnACPower=no`, the computer stays in sleep while the charger is connected. The 2 hours start when you disconnect it.
Without `HibernateDelaySec`, the computer hibernates only when the battery is [almost empty](https://www.freedesktop.org/software/systemd/man/latest/systemd-sleep.conf.html).

**Test:** set `HibernateDelaySec=2min`, disconnect the charger and run `systemctl suspend-then-hibernate`.
After 2 minutes, the computer wakes, writes the memory and turns off. Then set `2h` again.

## 8. Use it for the lid

- **KDE Plasma:** in the power management settings, set the sleep mode to *Standby, then hibernate*. Do this for each power profile.
- **Desktops that leave the lid to systemd** *(not tested)*: make this file, then restart the computer.

  ```ini
  # /etc/systemd/logind.conf.d/lid.conf
  [Login]
  HandleLidSwitch=suspend-then-hibernate
  ```

To see what occurred: `journalctl -b -t systemd-sleep`

## Problems

| Problem | Cause and solution |
|---|---|
| `/sys/power/disk` shows `[disabled]` | A program uses secret memory. Find it with `sudo grep -l secretmem /proc/[0-9]*/maps`, then close it. The number in the path is the process ID |
| The same, and no such program | Kernel lockdown, usually from Secure Boot. `/sys/kernel/security/lockdown` must show `[none]` |
| KDE only sleeps, without a message | Hibernation is not available. Do steps 1 and 6 again |
| The computer starts normally, and the programs are closed | The kernel did not find the image. Check `resume=`, the offset and the initramfs |
| The start is slow | This is normal. The computer reads the image from the disk |

## Remove it

1. Delete `/etc/systemd/sleep.conf.d/hibernate.conf` and, if you made it, `/etc/systemd/logind.conf.d/lid.conf`.
2. Select the normal sleep mode in the desktop settings.
3. Remove the two kernel parameters and the initramfs change.
