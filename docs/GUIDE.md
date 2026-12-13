# Getting started with FM27 Trainer

Use a **single-player save on this computer**. Make a separate backup before editing. Keep the game paused while applying a plan or using Undo.

[Windows ZIP](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Windows.zip) · [macOS DMG](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-macOS.dmg) · [Linux Proton package](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Linux-Proton.tar.gz) · [All releases](https://github.com/SemHiel2003/fm27-trainer/releases)

## Windows and PC Game Pass

1. Extract the ZIP and open **FM27 Trainer.exe**. The Windows build is unsigned. If security software blocks it, check the source and report the exact detection and file hash. Keep your protection on.
2. Use **Start via Steam** or **Xbox / Game Pass**. You can also launch the installed desktop game from Steam or the Xbox app. Cloud Gaming and Xbox consoles run on a different machine.
3. Load a save and wait for your team to appear. If the connection fails, use **Reconnect**. The trainer needs no BepInEx, Harmony, skin or additional DLL on Windows.

## macOS

1. Drag **FM27 Trainer** from the DMG into Applications. For screen reading, grant Screen Recording access in System Settings → Privacy & Security, then reopen the app.
2. Save your game, close FM completely and sign in to Steam.
3. Choose **Start FM with module** in the trainer and load a save. Repeat this after an update to load the matching module. Starting from Steam directly still allows reading screenshots and planning offline.

## Linux

Follow the [Proton guide](LINUX.md) to start the trainer with FM in the same Steam session. For GNOME or KDE on Wayland, save a PNG screenshot and use **From file**.

## Your first plan

1. If you want to review the plan before any automatic changes, switch off **Keep training on plan automatically** on the Training page. Check the manager and training team.
2. Open **Tactical Effectiveness → Breakdown** in FM and keep the whole panel visible. Click **Read FM screen** or use **From file**. Review all 17 factors and four bars. For a partial reading, correct missing or uncertain numbers with **Adjust values manually**, then **Confirm values**. Each missing gauge needs a value before you can confirm. A calculated bar is an average of the available factors. A lower Tactical Complexity is better.
3. Click **Training → Preview**. Compare the first week, date, matches and available slots with FM. National teams use international sessions and skip individual development. The tactical understanding controls on Squad target the selected club training team. Other player actions target the first team.
4. The December Steam 27154886 and PC Game Pass 0.9.2667.0 profiles start **read-only** pending live testing. To test edits, first back up the save, then enable **Allow changes on an untested FM build** under Settings → Live in FM. This permission lasts for the current connection. If anything looks wrong, leave it off.
5. Choose **Apply training now**. Only future days are eligible. FM may refresh its calendar after Continue. Automatic training checks the date every eight seconds and rechecks the plan after two minutes on the same date. Save in FM only after checking your changes.

## Troubleshooting

| Symptom | What to check |
|---|---|
| An old link gives a 404 | Use [Releases](https://github.com/SemHiel2003/fm27-trainer/releases) and expand Assets. Check the package version in the sidebar. |
| No manager or calendar | Load the save fully, select the right manager and confirm you control that team's training. An unemployed manager has no calendar. Report the game date if only one save fails. |
| Training looks frozen | Wait until FM has finished processing. Preview again after a team or fixture change. If the date is uncertain, the trainer blocks writes. |
| FM exits on Mac | Try launching FM from Steam alone. If that works, quit it, reopen the latest trainer and use Start FM with module. Check `launch.log` and the macOS crash report if it happens again. |
| Missing gauges | Keep the entire Breakdown visible, including the labels and bars. On Windows install the OCR language for your FM interface. If the Mac reader falls back to English, try an English Breakdown or restart the app to retry the full reader. On Linux check the Tesseract language data. Use a full-resolution PNG. |
| Skin Manager or Harmony errors | These messages belong to separate mods. Check their logs and installed versions. The trainer requires neither mod. |
| A backup is empty or missing | Use FM's **Save As** to make a local copy. Cloud, redirected and custom save folders may be outside the default location. |

## Reporting a problem

Include the trainer version, OS, store, FM build from Settings, game date, team type and exact error in a [GitHub issue](https://github.com/SemHiel2003/fm27-trainer/issues) or forum reply. For connection issues check `connection.log`. For incorrect readings look for `last-breakdown.png` and `last-analysis.txt` under **Settings → Open app folder**. Remove private details before sharing logs or screenshots. There is no need to post a save publicly.
