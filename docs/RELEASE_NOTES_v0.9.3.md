QClipz 0.9.3 fixes recordings on laptops with two graphics chips, adds a countdown before recording, and opens faster. Recommended for everyone on 0.9.x.

**Download:** `QClipz_0.9.3_x64-setup.exe` below. It updates older versions in place.

> The installer isn't code-signed yet. If Windows shows "Windows protected your PC", click **More info → Run anyway**. SHA-256: `5174b4243669465d04770db501f80a9251ab307757e8d0a7164d2b39d1575ba0`

### New
- **Countdown before recording.** A large number counts down over the area (3 seconds by default; 1–10 seconds, or off, under **Output**). The floating bar reads *Starts in* with a **Cancel** button, and cancelling saves nothing. Capture warms up during the countdown, so the video starts exactly when it ends instead of a second or two after you press Record.

### Fixed
- **The floating bar showed up as a black box in recordings, and the cursor blinked while recording.** On many laptops with two GPUs (for example Intel + NVIDIA), QClipz couldn't use Desktop Duplication and fell back to an old capture method that draws QClipz's own windows black, makes the cursor flicker, and records only a few frames per second. QClipz now asks Windows to run its own ffmpeg on the power-saving GPU (the one driving your screen), just like Settings > Graphics > *Power saving*. A choice you made there yourself is left alone. If Desktop Duplication still isn't available, QClipz uses Windows Graphics Capture before the old method.
- **Empty recordings on a busy PC.** A recording could end up with no video at all; it now records normally, and if nothing arrives you get a clear message with no leftover files.
- **QClipz came back behind other windows** after Stop or Cancel.
- Pressing Record twice at the same moment could leave a second recorder running, and a crashed QClipz could leave ffmpeg running in the background.
- A microphone that can't be opened is reported when you start, instead of producing a silent track.
- Arrow keys in the area overlay can no longer push the area off the screen.

### Changed
- **Opens faster:** on a cold start the window is ready in about half the time, because the floating bar, border and countdown are prepared just after the main window appears.

### Licenses
QClipz is MIT-licensed. This installer bundles FFmpeg 8.1.1 (gyan.dev full build, GPLv3); its source is attached as `ffmpeg-8.1.1.tar.xz`. See THIRD_PARTY_NOTICES.md.
