<h1 align="center">Minitool Shadowmaker Pro 5 - Disk Imaging and Backup Suite on Windows 10/11</h1>

<p align="center"><i>Minitool Shadowmaker Pro 5 is a Windows backup and disk imaging program from MiniTool Software, used to clone drives, schedule backups, and restore a PC when things go wrong. It suits home users and small offices that want a straightforward safety net for their data without a server room.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Minitool Shadowmaker Pro 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://gitjacq54.github.io/minitool-shadowmaker-pro-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Minitool Shadowmaker Pro 5

Minitool Shadowmaker Pro 5 is a disk imaging and backup suite for Windows 10 and 11, built by MiniTool Software as a commercial follow-up to their free ShadowMaker edition. Where built-in Windows backup tools focus on a single recovery path, this program layers system cloning, scheduled incremental backups, and bootable recovery media into one interface. The name refers to the shadow copy mechanism used to capture a consistent snapshot of a drive while Windows keeps running.

The program is aimed at the ordinary machine on a home desk or small office network: system drives that need a full clone before a hardware swap, family photo folders that only ever grow, and documents that would be painful to lose. It runs alongside your existing antivirus and cloud sync tools rather than replacing them, acting as a local image-based backup layer that catches the whole disk rather than individual files.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core or better |
| RAM | 2 GB | 8 GB |
| Network | Not required for local backups | Gigabit Ethernet for network destinations |
| Storage | 1 GB free for installation, plus backup destination space | External drive at least twice the size of the source disk |
| Product-specific | UEFI or Legacy BIOS with recovery media support | USB flash drive of 8 GB or larger for bootable rescue media |

## What It Does

* Clones an entire system disk, partition, or SSD onto a new drive so a replacement boots with Windows and all applications intact.
* Captures disk images of selected partitions and saves them to an internal drive, external USB disk, or network share.
* Runs scheduled backups on hourly, daily, weekly, or event-driven triggers, with incremental passes that store only changed blocks.
* Restores individual files or full disks from a previously created image, including bare-metal recovery to different hardware.
* Builds bootable WinPE recovery media on a USB stick so a non-booting PC can be recovered without the original Windows install.
* Creates a system image of the running Windows installation on demand, without rebooting into a separate environment.
* Verifies backup image integrity and cleans up old versions according to a retention rule you set.

## Why It's Useful

If you have ever swapped a failing laptop drive and found yourself reinstalling Windows, drivers, and every application from scratch, a disk clone is the shortcut you wish you had known about. Minitool Shadowmaker Pro 5 copies the whole system partition to the new disk, and after the swap the machine boots up as if nothing happened. That one workflow alone justifies keeping the program around for anyone who upgrades hardware more than once a decade.

Files that are only edited occasionally, like tax documents, family photos, or a folder of scanned letters, are exactly the ones that no cloud sync will help you if a drive dies. A scheduled incremental backup captures the first full image and then only the changed blocks, so it runs quickly in the background and does not force you to remember to press anything. When something goes wrong, you can pull a single file back out of the image rather than restoring the entire disk.

The bootable recovery media is the part people overlook until they need it. If Windows fails to start after a bad update or a corrupted driver, the rescue USB lets you boot into the recovery environment, find your latest image on the external drive, and restore the system without touching a command line. It turns a potentially days-long repair into a process measured in tens of minutes.

## Getting Started

1. Download the installer from the MiniTool ShadowMaker Pro 5 page, run it, and accept the license terms. Sign in with a MiniTool account if prompted to activate the Pro license.
2. Open the program and go to the Backup tab. Choose Disk or Partition backup, then select the system drive and any data partitions you want included.
3. Click Destination and point the backup to an external USB drive or a network folder that is separate from the disk being backed up.
4. Open Schedule in the backup task settings and set a daily or weekly schedule with incremental backup enabled, so future runs only store changes.
5. Press Back Up Now to run the first full image. When it finishes, open the Manage tab and click Verify to confirm the image is intact.
6. Use the Tools menu to create bootable media on a USB flash drive, then label the drive and store it somewhere you will find it in an emergency.

## Common Tasks

**Clone a system disk to a new SSD.** Connect the new drive by USB or a spare SATA port, open Tools > Clone Disk, pick the old system disk as the source and the new SSD as the target, then confirm. Shut down, swap the drives, and the machine boots from the clone.

**Schedule a weekly backup of the documents folder.** Choose Backup > Disk and Partition, select only the data partition, and set the destination to an external drive. Open Schedule and pick Weekly with a day and time, then enable incremental backup and save the task.

**Recover a single file from an old image.** Open the Restore tab, select the backup image containing the file, and browse the image tree in the file explorer view. Tick the file or folder you need, choose a restore path off the original disk, and start the restore.

**Boot into recovery media on a broken PC.** Insert the rescue USB created earlier, power on, and select it in the BIOS boot menu. When the WinPE recovery environment loads, open Restore, point it at the latest image on the external drive, and run a full system restore.

## FAQ

### Can Minitool Shadowmaker Pro 5 back up to a NAS or network share?

Yes. When you choose the backup destination, pick the Network option and enter the UNC path or mapped drive to your NAS. Credentials can be saved in the task so scheduled runs do not prompt each time.

### Does cloning a disk to a smaller SSD work?

Cloning to a smaller target works when the used space on the source disk is smaller than the target capacity. The program offers to shrink partitions during the clone so the data fits. It will warn you if the data cannot be squeezed onto the new drive.

### What is the difference between a backup image and a clone?

A backup image is a compressed file stored on another disk that you restore later. A clone is a direct sector-level copy onto a second physical drive that is immediately bootable. Use clones for hardware swaps and images for ongoing protection.

### Can I restore to a PC with different hardware?

Full-disk restore to new hardware is supported, though Windows may ask for new drivers after the first boot. Have the network or chipset drivers ready on a USB stick, since the restored system was captured on the original motherboard.

## Notes

Minitool Shadowmaker Pro 5 is a commercial product of MiniTool Software Limited. Windows, WinPE, and related marks are property of Microsoft Corporation. Feature availability and licensing terms are set by the vendor and may change between releases.