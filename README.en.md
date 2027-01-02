<div align="center">

<img src="docs/logo.png" alt="" width="82">

# super-airpods

[简体中文](README.md) · English

**Open your AirPods case to check the batteries. Click the Windows tray icon to change volume or noise control.**

[Download for Windows](https://github.com/Liu223344/super-airpods/releases/download/0.6.0/super-airpods.exe) · [Release notes](https://github.com/Liu223344/super-airpods/releases/latest) · [Report an issue](https://github.com/Liu223344/super-airpods/issues/new)

Windows 10 version 2004 or later / Windows 11 · x64 · GPL-3.0

</div>

> [!IMPORTANT]
> **Have a wired mouse, keyboard or touchpad ready before installing.** Full control changes the driver configuration of a compatible Bluetooth adapter. Bluetooth peripherals may disconnect or fail to reconnect. See [Uninstall and recovery](#uninstall-and-recovery) if this happens.

[Heart rate](#heart-rate-history-and-overlay) · [Battery and audio](#battery-and-audio-transfer) · [Installation](#installation) · [Troubleshooting](#troubleshooting)

## From the case to the tray

<p align="center">
  <img src="docs/en/nearby.png" width="31%" alt="Open case showing each battery and a Connect button">
  <img src="docs/en/connecting.png" width="31%" alt="Connecting button that cancels the connection when pressed">
  <img src="docs/en/quick.png" width="31%" alt="Connected tray panel with volume and listening modes">
</p>

| Action | What happens |
| --- | --- |
| Open the case | Check both earbuds and the case. Choose **Connect** or turn on automatic connection in settings. |
| Click **Connecting** | Cancel the attempt. After a successful connection the panel stays open for five seconds. |
| Left-click the tray icon | Open the quick panel. Click again or click outside to dismiss it. |
| Drag the volume slider | Adjust Windows output volume and see the percentage. |
| Choose a listening mode | Switch between the modes your AirPods support. Put the earbuds in if the buttons are dimmed. |
| Click **Connected** | Disconnect. Hover over the status button to reconnect. |
| Right-click the tray icon | Open **Settings** for the full interface. |

## Heart rate history and overlay

With AirPods Pro 3 connected, open **Windows settings → Heart rate** and enable measurement. Readings are stored on this PC. The screenshots use simulated data.

<p align="center">
  <img src="docs/en/heart.png" width="38%" alt="Heart rate controls showing 72 BPM and the overlay settings">
  <img src="docs/en/history.png" width="38%" alt="Five-minute chart showing a live reading of 72 BPM and an earlier reading of 87 BPM">
</p>

- **Inspect an earlier reading.** The chart starts with the full day, from midnight to midnight. Hover over a point for its time and BPM. The large number stays on the latest reading.
- **Follow the latest reading.** Press ▶ to follow the newest sample. From the full-day view this opens a five-minute window. If you already zoomed in, it keeps your time range. Press ⏸ to pause scrolling while recording continues.
- **Review a time range.** Use − and + to zoom. Drag the chart or slider to move through the day and pause following.
- **Keep the reading on screen.** Turn on **Show heart rate on screen**. Choose a transparent trend line with a number or just the number. Adjust size, color, position and always-on-top behavior.

| Trend + BPM | BPM only |
| :---: | :---: |
| <img src="docs/en/trend.png" width="230" alt="Pink trend line ending at 72 BPM"> | <img src="docs/en/bpm.png" width="230" alt="An orange 128 BPM reading using zone colors"> |

### Back up or restore readings

Under **Heart rate history**, select **Export CSV** to save all dates. The file contains `Date,Time,BPM` in plain text. Keep it private and outside the installation folder. **Import CSV** merges readings without adding duplicates when you import the same file again.

The uninstaller offers to export existing records. Cancelling the export prompt or encountering an export error stops the interactive uninstall.

## Battery and audio transfer

<p align="center">
  <img src="docs/en/battery.png" width="38%" alt="Battery details with a discharge curve and estimated listening time">
  <img src="docs/en/sources.png" width="38%" alt="Audio transfer with separate AirPlay and Bluetooth sources, input gain and output volume">
</p>

Open **Battery details** and choose an earbud or the case. Switch between one hour and 24 hours, then hover over the chart to inspect a sample. Remaining listening time appears after enough continuous discharge data has accumulated. If the case reading is missing, put one earbud inside and leave the lid open for a fresh report. A missing reading does not mean zero charge.

**Audio transfer** lets you hear your phone and PC together. Check that the default output at the top is your AirPods, then choose a route.

- **Bluetooth** — Pair the phone in Windows, then connect it on the Audio transfer page. For quiet audio, check the phone’s media volume first. If input gain is available, start at 0 dB and increase gradually. Reduce it if the audio distorts.
- **AirPlay** — Download and start the optional receiver. Join the same local network on both devices, then select **super-airpods** in the iPhone Control Center media player. The PC name with a Bluetooth icon uses Bluetooth. A running receiver can still be waiting for audio.

## Installation

1. Download [super-airpods.exe](https://github.com/Liu223344/super-airpods/releases/download/0.6.0/super-airpods.exe). It includes the app, service and USBip components. The installer is unsigned. Check the source and hash below.
2. Run the installer as administrator. It upgrades existing installations in place. Restart if prompted.
3. Read the welcome screen and pair your AirPods in Windows Bluetooth settings.
4. Right-click the tray icon and open **Settings → Windows settings**. Enable the case popup. For manual connection, turn off automatic connection on case open.

<details>
<summary>Verify the 0.6.0 installer</summary>

Run this in PowerShell from the download folder.

```powershell
Get-FileHash .\super-airpods.exe -Algorithm SHA256
```

The expected SHA-256 for both installer names is

```text
dc16ed0b0b7f46f102563e29e5a5774dd297e74f81313d29ad4d2392776a95c3
```

</details>

## Updates

Versions 0.5.5 and later check [this repository](https://github.com/Liu223344/super-airpods/releases) when the service starts and every five hours after that. You can also use **Windows settings → Updates → Check for updates**. Versions through 0.5.4 should upgrade manually.

Since 0.5.8, you can cancel a download by clicking the progress ring. **Installation starts only when you click Install.** Restarting Windows or dismissing the prompt will not install the update. Bluetooth briefly disconnects during installation, so finish calls or games first.

The 0.6.0 release includes an identical copy named `wair-pods-Setup.exe` for older updaters. Download just one file.

## More controls

<p align="center">
  <img src="docs/en/home.png" width="31%" alt="Home screen with battery levels, Check sound and noise control">
  <img src="docs/en/controls.png" width="31%" alt="Stem controls for press speed and hold duration">
  <img src="docs/en/mixer.png" width="31%" alt="Mixer with individual input and output volume sliders">
</p>

From left to right, the home screen, stem controls and mixer. Available options depend on your model, firmware and Bluetooth adapter.

## Supported AirPods

Battery reporting is supported across the AirPods, AirPods Pro and AirPods Max families. AirPods 2 lack active noise cancellation. AirPods Max use head detection. Heart rate requires AirPods Pro 3.

For games and calls, compatible models such as AirPods 4 and AirPods Pro 2 or 3 can use the **Headset (A2DP, …)** input. Older models may switch to mono when an app opens the hands-free microphone. Select the PC microphone to keep stereo playback.

## Troubleshooting

**Windows plays audio but controls are unavailable**

The audio and control connections are separate. Try **Check sound** for playback problems. For control issues, check the message on the home screen.

- **B2** — Windows has regained the adapter after repeated failures. Put both earbuds in the case, close it and wait for disconnection. With a backup input device ready, recheck the connection and confirm the adapter takeover. Reconnect after it finishes.
- **Control connection unavailable** — Retry the control connection if offered. Include the AAP error code in a bug report.
- **B3** — Limited mode. Full control needs a compatible USB Bluetooth adapter, which can be built in. Repeated pairing will not fix an incompatible adapter.

**Connecting from Windows immediately disconnects**

In manual mode, the app may reject a connection made elsewhere around the time the case opens. Use the **Connect** button in the case popup.

**Setup fails to configure the service**

Save the installer log. If Windows is shutting down and reports error 1115, wait for a full restart before retrying. When [reporting an issue](https://github.com/Liu223344/super-airpods/issues/new), include your AirPods model, Windows version, adapter, error code and relevant log lines. Redact personal information and Bluetooth addresses.

## Uninstall and recovery

The service uses WinUSB and a virtual adapter to return Bluetooth access to Windows. Exiting the tray app leaves the driver configuration in place.

1. Switch to wired input devices or a touchpad if needed.
2. At the bottom of **Windows settings**, choose **Uninstall super-airpods**, then confirm. To keep settings and history, decline their removal.
3. If the app cannot open, use **Windows Settings → Apps → Installed apps** (Apps & features on Windows 10). Uninstall **super-airpods** or its older name **wair-pods**. The uninstaller attempts to restore the original Bluetooth driver.
4. Restart and check Bluetooth. If problems persist, note the Device Manager error and use the Bluetooth driver supplied by your PC manufacturer.

## CLI and MCP

Start the matching `wair-pods.exe` in the same Windows logon session. Run these examples from the repository root or use `wair-cli.exe` in the installation folder.

```powershell
.\target\debug\wair-cli.exe devices
.\target\debug\wair-cli.exe connect 001122334455  # Use the address returned by devices
.\target\debug\wair-cli.exe status
.\target\debug\wair-cli.exe battery
.\target\debug\wair-cli.exe mode anc              # off, transparency, adaptive, anc
.\target\debug\wair-cli.exe disconnect
```

Device commands write JSON to stdout. Exit code 0 means a successful query or submitted request, 1 an operation error, and 2 invalid arguments. Check `status` after an asynchronous connection or disconnection. A disconnected pair returns `connected: false`. Unknown levels are `null` and `batteryCached` marks readings carried over from the previous session.

The installer, app, CLI and MCP server support English (`en`), Simplified Chinese (`zh-CN`), Traditional Chinese (`zh-TW`), Japanese (`ja`), Korean (`ko`), German (`de`), French (`fr`), Spanish (`es`) and Italian (`it`). On a fresh interactive install, select the language before the license agreement. Setup preserves existing preferences. To change the language later, go to **Windows settings → Appearance and shortcuts → Language**.

CLI and MCP help, errors and tool descriptions use the first available setting: `--lang`, the `WAIR_LANG` environment variable, the tray language preference, then the Windows display language. For example, run `wair-cli --lang ja --help` or set the MCP client's `args` to `["mcp", "--lang", "ja"]`. Tool names, JSON fields and enum values stay the same in every language.

For an MCP client with stdio support, set the absolute path to the executable. This example uses the default installation folder.

```json
{
  "mcpServers": {
    "super-airpods": {
      "command": "C:\\Program Files\\wair-pods\\wair-cli.exe",
      "args": ["mcp"]
    }
  }
}
```

Available tools include `list_devices`, `get_status`, `get_battery`, `connect`, `disconnect`, `set_listening_mode`.

## Building from source

Use Windows x64, stable Rust with the MSVC toolchain and the Windows SDK. The packaging script builds the native audio libraries and downloads the required models.

Packaging requires Inno Setup 6 (e.g. 6.7.3) or 7. The repository [includes the Simplified and Traditional Chinese translations](installer/Languages/README.md). Keep the English, Japanese, Korean, German, French, Spanish and Italian files that ship with the compiler. Before building, `build.ps1` looks for a complete installation of 7, then 6, and lists missing files if neither is usable.

```powershell
git clone https://github.com/Liu223344/super-airpods.git
Set-Location super-airpods
git switch --detach 0.6.0
cargo build --locked
cargo test --locked
.\build.ps1
```

The release installer is written to `dist\super-airpods.exe`.

## Credits and license

[Liu223344](https://github.com/Liu223344) maintains super-airpods independently, based on [Yurcek/wair-pods](https://github.com/Yurcek/wair-pods) v0.5.4 and [WPods](https://github.com/FPNDev/wpods) by fpndev (rimjoeh). Thanks to [the contributors](https://github.com/Liu223344/super-airpods/graphs/contributors) and the [upstream contributors](https://github.com/Liu223344/super-airpods/blob/d34137c76925cb7098a9e6a5d945fc4ed2f40e3b/README.en.md#credits-and-support).

See [GPL-3.0](LICENSE) and [third-party notices](THIRD-PARTY-NOTICES.txt). This project is independent of Apple Inc. AirPods and other trademarks belong to their respective owners.
