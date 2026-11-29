# Equalizer and device support

NovaMix 0.21.0-alpha.4 adds a device-independent, ten-band stereo parametric equalizer to each of its PC and Chat streams. It runs in the existing C++ WASAPI worker, before ChatMix gain and the final limiter. The native Rust/Iced panel edits profiles and draws a vector response graph; it does not process audio. Closing the panel leaves the EQ running.

## Device boundary

The mixer/EQ accepts the selected Windows endpoints and has no dependency on SteelSeries HID. Headphones, speakers, HDMI and Bluetooth playback can receive the combined output. Two distinct playback endpoints are still required as the PC/Chat input streams, with a third as the final output; this feature does not create virtual endpoints.

The Nova Pro Wireless HID implementation remains the only verified hardware integration. Its wheel, mute state, batteries and OLED are separate from the generic DSP. Other headset buttons or dials will require a model-specific integration and actual device testing. Their availability cannot be inferred from support for ordinary Windows playback. Keyboard interception retains the previous routing guard and releases to Windows for external defaults.

## Profiles and processing

- Ten peaking or shelving biquads per stream; independent left/right histories.
- 48 kHz processing after the existing source-rate conversion.
- Integer settings: frequency in Hz (20–20,000), gain in tenths of a dB (−120 to +120), Q in hundredths (30–1,000); peak/low-shelf/high-shelf types. Shelf slope is fixed at S=1 and does not use Q.
- Intensity multiplies band gains in dB. Flat and bypass are transparent after the transition.
- Optional automatic preamp attenuation samples the combined response on a logarithmic grid plus exact band centres, DC and Nyquist. This is headroom estimation, not an absolute transient peak guarantee; the final mixer limiter remains active.
- Separate old/new chains crossfade over 480 samples (10 ms) when profiles change. New edits are coalesced without inserting more audio buffering. Ten milliseconds is a transition duration, not a measured end-to-end audio latency claim.
- Fixed-size filter state; no per-sample allocations, locks, device calls or coefficient calculation. Coefficients/headroom are prepared only when a profile changes.

The coefficients independently implement the standard equations described in the [W3C Audio EQ Cookbook](https://www.w3.org/TR/audio-eq-cookbook/). NovaMix's eight bundled curves are original defaults in `assets/eq-presets.json`; they are not branded Sonar profiles or device calibration measurements.

## Storage and IPC

The engine stores complete PC/Chat profiles in `streams.ini`. Older installations start with flat, bypassed profiles. A bounded, versioned integer representation updates one complete channel atomically through the existing authenticated loopback IPC. Invalid/truncated/out-of-range profiles cannot partially replace the current curve. The UI coalesces consecutive profile edits while preserving channel/start/stop command order.

Exported JSON uses `format: "novamix-eq"`, `version: 1`, a user-visible name and a profile. Import validates format/version, all ten bands, numeric ranges and name length. An imported profile becomes a custom curve. Import/export contains no app lists, endpoint IDs, USB paths or audio samples.

## Verification

`NovaMix.exe --equalizer-self-test` runs without opening an audio endpoint or USB device. It verifies transparent bypass/flat, reference peak and shelf responses, rendered sine gain/cut, strength, automatic headroom, stereo isolation, extreme valid parameters, rapid-edit transitions and a two-channel processing benchmark. The API test covers atomic rejection and preference round trips; native preview verification checks complete profiles through production IPC. Rust tests check the independent graph equations, preset validation, JSON bounds and queue ordering. Synthetic UI captures cover both languages, narrow windows and advanced controls.
