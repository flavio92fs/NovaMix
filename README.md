# NovaMix for Windows

NovaMix is an open-source two-stream audio mixer and parametric equalizer for Windows. Balance PC audio and chat apps, play the mix through headphones or speakers, and keep each app’s own Windows volume where you set it. Optional **SteelSeries Arctis Nova Pro Wireless** integration adds headset-wheel control, battery/microphone status and the base OLED display. Hardware controls for other headset models are not implemented yet.

**Native UI preview — 0.21.0-alpha.5:** This branch replaces the Electron panel with a Rust/Iced interface. The native installer contains no Electron, Chromium, Node.js or WebView2 runtime. The tested C++ audio/HID engine is retained for this first migration stage. See [native UI notes](docs/NATIVE-UI.md) for scope, builds and verification.

![NovaMix mixer in English, shown with demo data](docs/mixer.png)

## Download

Download the **[native Iced preview installer for Windows x64](https://github.com/flavio92fs/NovaMix/releases/download/v0.21.0-alpha.5/NovaMix-Setup-x64.exe)** and its [SHA-256 checksum](https://github.com/flavio92fs/NovaMix/releases/download/v0.21.0-alpha.5/NovaMix-Setup-x64.exe.sha256). The [stable release](https://github.com/flavio92fs/NovaMix/releases/latest) remains available separately.

**Requirements:** Windows 11 x64 and two distinct Windows playback endpoints to use as input streams. Playback can use any compatible Windows output; a Nova base connected by USB is only needed for the Nova-specific hardware controls. The included wizard is designed for one standard VB-CABLE endpoint and an unused digital output, such as S/PDIF. If your PC has no usable spare digital output, supply another distinct virtual playback endpoint and choose it in **Streams**. The final playback output must be a third endpoint.

The NovaMix installer is unsigned, so Windows SmartScreen may prompt you. The optional VB-CABLE driver runs through VB-Audio’s own installer and requires administrator approval. To verify the download, run `Get-FileHash .\NovaMix-Setup-x64.exe -Algorithm SHA256` in PowerShell and compare the result with the checksum file.

## Install and route audio

1. Connect your playback device (and the Nova USB base if using Nova hardware controls). Quit any running NovaMix instance from its tray icon before upgrading. Close any running Audio Setup window as well.
2. Run **NovaMix Setup**. Leave the VB-CABLE option enabled if you need it, then follow the vendor setup. Restart Windows when the driver is newly installed.
3. Open **NovaMix Audio Setup** from the Start menu. On Italian systems it may appear as **Configura audio NovaMix**. Select three different endpoints.

   | Field | What to select |
   | --- | --- |
   | **PC stream** | An unused digital output or a separate virtual playback endpoint. Leave the physical digital port unplugged if you use it for this stream. |
   | **Chat stream** | **CABLE Input**, the standard VB-CABLE playback endpoint, or **NovaMix Chat** if already renamed. |
   | **Play through** | **Headphones (Arctis Nova Pro Wireless)**, or the device where you want to hear the combined mix. |

4. Optionally rename the stream endpoints **NovaMix PC** and **NovaMix Chat**. The wizard can also hide or restore the optional **CABLE In 16ch** endpoint. Select **Save and open NovaMix**, then **Start audio**. If the wizard cannot select one of your virtual endpoints, open NovaMix from Start and configure all three endpoints in its **Streams** tab.
5. In **Windows Settings → System → Sound**, set the **PC stream** as your default output. In **Sound → Volume mixer**, set the output for Discord, WhatsApp, Telegram, or any other chat app to the **Chat stream**. If an app has its own audio output setting, select the same Chat endpoint there. Keep your headset microphone selected as the app’s input.
6. Play something from each group and check the PC and Chat meters in **Streams**. Use the on-screen ChatMix slider or **1%** buttons. With supported Nova hardware, press the headset wheel to enter ChatMix, then turn it.

You can use a different playback device, such as Bluetooth speakers. Select **Stop audio**, choose the device in **Streams**, and restart the mixer. To return to direct playback when NovaMix is closed, select your physical output as the Windows default and reset any chat apps that still point to VB-CABLE.

## Equalizer

Open **Equalizer**, select **PC** or **Chat**, and switch that channel from **Bypass** to **On**. Each channel has its own ten-band parametric EQ and retains its settings when the panel is closed or NovaMix restarts. No additional driver is needed.

![NovaMix equalizer with the Music preset, shown with demo data](docs/equalizer.png)

- Choose **Flat, Music, Cinema, Bass, Dialogue, FPS, Natural voice** or **Clear voice**. These are original NovaMix starting curves, not copies of the Sonar preset library. Adapt them to your headphones and the content.
- **Intensity** blends the filter gains toward flat in dB. **Bypass** compares with unprocessed audio.
- Drag graph points to change frequency/gain, or enable **Advanced controls** to select a band, its frequency (20 Hz–20 kHz), gain (±12 dB), Q (0.30–10.00) and peak/low-shelf/high-shelf type. Shelves use a fixed monotonic slope. The graph displays the filter curve before automatic gain compensation.
- **Automatic gain compensation** reduces preamp gain when the curve boosts the signal, preserving headroom. The existing final mixer limiter remains active. Changes use a short crossfade without adding another audio buffer.
- Give the curve a name and **Export preset** to a versioned JSON file; **Import JSON** loads a validated NovaMix profile into the selected channel. Exports contain the curve and its name, not audio recordings or device identifiers. The current PC/Chat curves are also saved automatically in `streams.ini`.

Set any headset/base EQ to **Flat** to avoid stacking equalizers. Chat EQ affects incoming chat audio, not your microphone. The EQ only processes audio routed through the NovaMix streams; direct playback and an iPhone's direct Bluetooth connection bypass it. Choose **Stop audio → Streams → Play through** to change the final output.

See [equalizer design and validation](docs/EQUALIZER.md) for DSP details and the headset-support boundary.

## Controls and system tray

- **ChatMix** balances PC and Chat. At the center, both streams are at full level. The mix volume adjusts the combined output.
- **Headset volume** adjusts the base’s physical volume. **Use keyboard volume controls** lets compatible media keys or wheels adjust that physical level while the Windows default output belongs to the Nova route. Selecting Bluetooth speakers, HDMI or another external Windows output automatically restores normal Windows volume/mute keys; returning to Nova restores headset control. Renamed PC/Chat endpoints are matched by ID. If NovaMix plays to another output instead of the Nova headset, it does not take over the headset volume keys for virtual-stream defaults. The base may show its own temporary volume pop-up.
- **System tray** shows hardware microphone mute and headset battery status. Enable **Show battery level as digits** for compact Segoe UI numbers. Use **Battery number background** to switch between a colored background with white digits and transparent icons with colored digits. The three battery colors follow your low and medium thresholds. **Number size** adjusts the font from 8 to 16 pixels at 100% scaling, with 12 pixels as the default. **Background size** adjusts the square independently from 8 to 16 pixels. At 16 pixels it fills the tray icon area, with the size following Windows display scaling. Hover to see the full percentage. You can configure three colors, both thresholds and an optional low-battery notification. Pin the icons in Windows taskbar settings if they appear in the overflow menu.
- **Base display** can show ChatMix, physical volume, hardware mute and battery readings. Those readings use the levels reported by the headset and base. Turning the display option off restores the base’s own menus.
- **Settings → Language / Lingua** switches between **English** and **Italiano** and saves your preference. Windows display language determines the default. Closing the panel keeps the mixer running. Use **Quit** in the tray menu to stop it.

## Troubleshooting and privacy

- **No audio:** Check all three endpoints and the signal meters. If an app is routed directly to the headset, it bypasses the mixer. Restart the app if it keeps playing through its previous endpoint.
- **An endpoint changed or disappeared:** Reconnect the device, select **Stop audio** if needed, and choose the new endpoint in **Streams**. Windows can assign a new device ID after a driver reinstall or USB configuration change. Renaming an existing endpoint is fine.
- **Headset controls or battery missing:** Verify that the USB base is connected and that another utility is not taking control of it. Other Arctis models and unverified USB variants may have different hardware controls.
- **Diagnostics:** Export a local report from **Settings**. Review device identifiers, endpoint names and USB traces before posting it publicly.
- **Local connection:** The Iced panel talks to the native mixer at `127.0.0.1`. Windows assigns a free port on each launch and NovaMix passes the current address and a session token to the panel. Your router, LAN IP and GitHub URL are independent of this connection.

## Start with Windows

Open **Settings > Startup > Start with Windows**. NovaMix starts in the system tray when you sign in. The switch manages only NovaMix’s entry for the current Windows user, requires no administrator privileges, and reflects the registered executable. Toggle it off to remove automatic startup.

## Build from source

Install **Rust stable** (MSVC toolchain, Rust 1.88 or newer), **Visual Studio Build Tools** with the **Desktop development with C++** workload, and a Windows 11 SDK. Open Windows PowerShell in this repository and run:

```powershell
.\build-release.ps1
```

The script builds the C++ engine and Rust/Iced panel, packages the locked dependency licenses, verifies the original VB-CABLE archive and produces the installer and checksum in `dist\`. For an offline build, prefetch the locked Cargo dependencies and pass the original vendor ZIP with `-CableArchive`. See [native UI build instructions](docs/NATIVE-UI.md). The optional legacy shell can still be built with `-Frontend Electron -ElectronArchive <zip>`; it is not included in the native installer.

The audio engine uses native WASAPI loopback and Windows USB HID. Rust/Iced provides the desktop panel with Direct3D 12 acceleration and a Tiny Skia software fallback. Wheel scrolling is animated only while moving, and the content stays centered when resizing. Title-bar maximization is disabled. Closing the panel releases the UI process; the audio engine and tray continue running. The project source is [MIT-licensed](LICENSE). See [third-party notices](THIRD-PARTY.md), the [changelog](CHANGELOG.md), and the [release checklist](RELEASING.md).

NovaMix is an independent project. SteelSeries and Arctis are trademarks of their respective owners.
