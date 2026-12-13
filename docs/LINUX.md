# FM27 Trainer on Linux (Steam Proton)

The package pairs the Windows trainer with three Linux helpers. Steam runs the trainer and FM27
in the same Proton session. The helper uses Tesseract for text recognition and captures the FM window.
An earlier version was tested by Ashcutus on Arch Linux with Hyprland, Steam build 26620374 and
Proton Experimental. The current Steam 27154886 profile still needs live testing.

## What you need

- FM27 from Steam, run with Proton.
- `tesseract` with English data, Python 3, ImageMagick 6 or 7 (`convert` or `magick`), and for the capture: `grim` on Hyprland or sway,
  or `xdotool` + ImageMagick's `import` on X11. Arch: `pacman -S tesseract tesseract-data-eng imagemagick grim`.
- On other Wayland desktops (GNOME, KDE) capturing FM's window is not supported yet: take a screenshot of the
  Breakdown yourself and use **From file** in the app. The helper still reads these images.

## Install

1. Start FM27 once with Proton, then close it. Extract the [Linux package](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Linux-Proton.tar.gz)
   to a permanent folder. Keep the three executable scripts together.
2. Copy `FM27 Trainer.exe` to `<Steam library>/steamapps/compatdata/4530370/pfx/drive_c/FM27Trainer/`.
   Create the last folder if needed. If you choose a different location, set `FM27_TRAINER_EXE` to its Windows path.
3. In Steam, open Football Manager 27 → Properties → General → **Launch Options**.
   Change the example path to your actual absolute path.

   ```sh
   "/home/YOU/FM27-Trainer/fm27-launch" %command%
   ```

4. Start FM27 from Steam and load a save. If you play in Dutch, install the Dutch Tesseract language
   data and put `FM27_OCR_LANG=nld+eng` before the command. Remove the launch option to stop using the helper.

On Ubuntu or Debian with X11, install `python3 tesseract-ocr tesseract-ocr-eng imagemagick xdotool procps util-linux`.
On Hyprland or sway, install `grim` for capture. The launcher uses the Steam Linux Runtime. See the
[getting started guide](https://github.com/SemHiel2003/fm27-trainer/blob/main/docs/GUIDE.md) for read-only mode.

## How it works

- `fm27-launch` sets `STEAM_COMPAT_LAUNCHER_SERVICE=proton`, which makes Proton start Steam's launcher service
  inside FM27's container. It also starts the helper and `fm27-trainer --wait`, then starts FM27 as usual.
- `fm27-trainer` waits for `fm.exe`, then runs the exe in FM27's session with
  `steam-runtime-launch-client --inside-app=4530370 -- wine "C:\FM27Trainer\FM27 Trainer.exe"`. Both then share
  one wineserver, so `OpenProcess`/`ReadProcessMemory`/`WriteProcessMemory` on `fm.exe` work as on Windows.
  You can also start it by hand while FM27 runs.
- `fm27-ocr-bridge serve` refreshes `host.alive` in `%APPDATA%\FM27 Trainer\linux-bridge` every 2 s while FM27
  runs. While that file is fresh, the app sends its capture and OCR requests there (`wine_bridge` in
  `app/src/vision.rs`) instead of using xcap and Windows.Media.Ocr. On Windows the folder never exists, so
  nothing changes there. The helper exits when FM27 closes. The trainer monitors FM itself when started with `--proton`.
- A manual **Read FM screen** brings FM's window to the front if it isn't visible, and gives focus back
  afterwards. The automatic read (the app's "auto-read" setting) never does: its capture request carries
  `"auto": true`, and when FM is not on screen (or another window is on top of it) the helper answers with an
  error, which the app shows as "waiting for the Breakdown in FM".
- OCR: the capture is made grey, scaled 2× (but never to more than 5120 px wide: the app already enlarges
  small text itself, so a fixed 2× on top fed Tesseract 10240×5760 images), contrast-stretched and inverted,
  then read by Tesseract (`--psm 3`). Words far apart on one line are split into separate lines, as Windows'
  OCR does (otherwise a title gets joined to the bar at the other end of its panel). An `ocr` request may
  carry `"upscale": N` to override the 2×.
- Cost: the helper runs at nice 10, Tesseract and ImageMagick single-threaded (a pass costs about half the CPU
  of the OpenMP default), and `grim` writes an uncompressed PNG. In the app, auto-read compares a coarse
  fingerprint of each capture with the previous one and does no OCR while FM looks the same, and without any
  sign of the Breakdown in the first OCR pass it skips the 1.5×/2× passes (a manual read still does them).

Testing: `fm27-ocr-bridge capture out.png [--auto]` captures FM's window; `fm27-ocr-bridge ocr out.png [UPSCALE]`
prints what the OCR reads. Logs: `~/.cache/fm27-ocr-bridge.log` and `~/.cache/fm27-trainer.log`.

## Limits

- English OCR is the default. Use `FM27_OCR_LANG` with installed Tesseract language data for other supported FM languages.
- Steam Deck: not tested. The scripts need a desktop session (Desktop Mode) for the capture.
