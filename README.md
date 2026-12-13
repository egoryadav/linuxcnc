<h1 align="center">Linuxcnc - Real-Time CNC Motion Control for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Linuxcnc - CNC controller, G-code interpreter, motion planning, mill and lathe control</i></p>

<p align="center"><img src="./assets/cover.png" alt="Linuxcnc on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open the Setup Guide</h2>
​
<p align="center">
  <a href="https://egoryadav.github.io/linuxcnc/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Linuxcnc

Linuxcnc is an open-source CNC control application maintained by the LinuxCNC project. It turns G-code into coordinated motion for mills, lathes, and routers, with a real-time motion planner and a configurable graphical front end.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 500 MB free | 2 GB SSD free |
| Interface | Parallel port or Ethernet motion card | Ethernet Mesa-style card with low-latency driver |

## Recipes

### Recipe 1: Load and verify a G-code program
​
Open a part file and check it parses before touching the machine.

1. Click **File > Open G-code** and select your `.ngc` file.
2. Switch to the **Preview** tab to render the toolpath.
3. Click **Verify** to run the interpreter check without motion.
4. Read the status pane for any line-numbered parse errors.

**Gotcha:** A file that previews cleanly can still fail at runtime if it calls a subroutine your config does not define.

### Recipe 2: Jog an axis to a safe position

Move the tool manually to a known spot before starting a job.

1. Press **F5** to enter Manual mode.
2. Select the axis with the **X**, **Y**, or **Z** buttons on the jog panel.
3. Set jog speed with the **Jog Increment** dropdown.
4. Hold the arrow key or click **Jog** until the DRO reads your target.

**Gotcha:** Jogging near a limit switch can trip an immediate e-stop if soft limits are not configured in the INI file.

### Recipe 3: Home all axes after power-up

Establish machine coordinates the controller trusts.

1. Confirm the machine is clear of stock and clamps.
2. Click **Machine > Home All** in the top menu.
3. Wait for each axis to seek its home switch and back off.
4. Check the DRO shows zero at each homed axis.

**Gotcha:** If an axis does not move, the home switch may be inverted in the HAL configuration and needs a signal flip.

### Recipe 4: Configure a new tool in the tool table

Register a tool so the controller knows its diameter and offset.

1. Open **Machine > Tool Table**.
2. Select an empty slot number and click **Edit**.
3. Enter the tool diameter, Z offset, and pocket orientation.
4. Click **Apply** then **Save** to write the `.tbl` file.

**Gotcha:** Changing a tool offset while a program is loaded can shift the active toolpath mid-run, so reload the program after edits.

### Recipe 5: Set work offsets for a fixture

Zero the DRO on a part corner rather than machine home.

1. Jog the tool to the part's reference corner.
2. Open **Machine > Work Offsets** and pick the G54 row.
3. Click **Touch Off** and confirm the axis values.
4. Repeat for each axis, then verify with **Machine > Show Offsets**.

**Gotcha:** Work offsets are stored per configuration, so switching between saved configs silently changes which G54 values load.

### Recipe 6: Trace a stalled motion fault

Diagnose why the machine stopped mid-cut.

1. Open the **Status** tab and read the last fault message.
2. Click **Machine > Show HAL Configuration** and inspect the motion pins.
3. Check the **Error** LED on the main panel for a following error.
4. Review the INI `[TRAJ]` velocity and acceleration limits against your job.

**Gotcha:** A following error often points at a drive tuning issue, not the G-code, so raising limits can mask a real servo problem.

## FAQ

### How does Linuxcnc handle real-time motion on Windows?

Motion planning runs in a real-time thread scheduled by the bundled latency-test driver, so step generation stays deterministic while the GUI runs in normal user space.
​
### Can I run my existing Mach3 or GRBL G-code in Linuxcnc?

Most standard G-code loads directly, but dialect differences in canned cycles and M-codes require checking the interpreter output and editing post-processor settings.

### What file formats does the tool table use?

Tool tables are stored as plain `.tbl` text files referenced by the INI configuration, so they can be edited in any text editor and version-controlled.

### How do I switch between mill and lathe configurations?

Each machine profile lives in its own folder with an INI and HAL file, and the launcher's configuration selector loads the chosen profile at startup.

## Notes

LinuxCNC is a trademark of the LinuxCNC project. Windows is a trademark of Microsoft Corporation. Configuration file layouts and HAL pin names may differ between LinuxCNC releases, so consult the documentation shipped with your installed version.

<!-- m:2ed6367852 -->

