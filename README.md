<p align="center">
  <img src="docs/images/forum-header.png" width="100%" alt="FM27 Trainer · Train your weakest areas">
</p>

<p align="center">
  <strong>Read your Tactical Effectiveness, let the app train your weakest areas,<br>
  and manage your club live, for Football Manager 27.</strong>
</p>

<p align="center">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-13%2B-000?logo=apple">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows">
  <img alt="Linux via Steam Proton" src="https://img.shields.io/badge/Linux-Steam%20Proton-26374b?logo=linux">
  <img alt="FM27" src="https://img.shields.io/badge/Football%20Manager-27-c8102e">
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-dea584?logo=rust">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-7c6cff">
</p>

<p align="center">
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.pt.md">Português</a> ·
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="docs/TECHNICAL.md">Technical notes</a>
</p>

<p align="center">
  <img src="docs/images/overview.png" alt="FM27 Trainer 0.2.9 · Tactical Effectiveness" width="95%">
</p>
<p align="center"><a href="https://ko-fi.com/semhiel"><img src="docs/images/ko-fi.png" width="312" alt="Donate on Ko-fi"></a></p>

---

FM27 introduced **Tactical Effectiveness**: four areas (Tactical Understanding, Player Ability, Player Buy-In,
Next Match Info) and 17 key factors. For Tactical Complexity a lower value is better. FM27 Trainer
reads those values from your game, works out a training plan aimed at your weakest areas, and writes it
straight into FM's training calendar, week after week.

## Features

**Read Tactical Effectiveness.** Open the *Breakdown* in FM and press *Read FM screen*. The app captures the
window, reads the labels with on-device OCR and measures all 17 pie gauges and 4 bars.

<p align="center"><img src="docs/images/welcome.png" alt="First run and screen reading" width="88%"></p>

**Automatic training, straight into FM.** *Apply training now* plans every upcoming week around your real
fixtures and writes the sessions into FM's own calendar. The rhythm comes from Sports Interactive's own presets:
recovery after a match, match preparation the day before, conditioning in pre-season. The tactical slots go to
your weakest areas. Match and travel days are left to FM, and nothing on or before today is touched.
FM's assistant re-plans the next one or two weeks every week (and whenever fixtures change), so
*Keep training on plan automatically* checks for a new game date every 8 seconds and rechecks the plan after two minutes on the same date. The activity log shows exactly what FM wanted and what was restored.

**Club tools.** Set the transfer and wage budget, heal injuries, lift suspensions, and bring morale back to the
top. Every change can be undone, and it only sticks once you save in FM.

**Transfers.** Sell a player straight to any club, or buy one: pick a club, pick a player from its first team,
set the fee and wage, check, and he is in your squad; the money moves between the two clubs at once. Every move
can be undone until you save in FM.

**Rules.** The Club page has the two switches FM's in-game editor offers for your manager: register players
anytime and change squad numbers anytime.

**Tactical understanding.** The Squad page shows how well the squad knows your current tactic, per area, and can
maximise it with one click, like FM's in-game editor does: every player's understanding of every setting goes to
100 %. FM lets it drop again every game week, so there is a switch to keep it at 100 % while the app is open.
Players who have never trained with the team yet are skipped until they have.

<p align="center">
  <img src="docs/images/club.png" alt="Club page with balance, transfer and wage budget" width="49%">
  <img src="docs/images/squad.png" alt="Squad page with morale, condition, injuries and actions" width="49%">
</p>

**Tactics.** The Tactics page reads your tactic from FM (roles in and out of possession, positions, attributes)
and shows per place how well the player fits, who in the squad fits better, the best eleven for the tactic and
roles that suit a player better. The scores are the app's own estimate, and nothing is changed in FM. Checked
live on the Mac; on Windows only in simulation so far.

**Planning and export.** Week and season plans as HTML (printable), CSV and JSON, even without the live module.

**Custom training weeks.** Drop an FM27 training schedule onto the window or choose **Training → Import .fmf**. [Assign individual weeks or repeat an ordered list](docs/GUIDE.md#import-a-club-training-schedule).

**English, Dutch and Portuguese.** Follows your system language; switch any time in the sidebar. Money can be shown in euro or Brazilian real (Settings → Currency).

## Install

Step by step, with what to do when the app does not connect: **[Getting started guide](docs/GUIDE.md)**.

| Platform | Download | Launch |
|---|---|---|
| Windows 10/11 | [Windows ZIP](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Windows.zip) | Extract the ZIP. Choose **Start via Steam** or **Xbox / Game Pass** for the locally installed PC game. |
| macOS 13+ | [Universal DMG](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-macOS.dmg) | Drag to Applications, open Steam, quit FM and use **Start FM with module**. |
| Linux | [Steam Proton package](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Linux-Proton.tar.gz) | Follow the [Linux guide](docs/LINUX.md) for the launcher and screen reader. |

**Version 0.2.10** recognises FM 27.2.0 on Steam (27154886) and PC Game Pass (0.9.2667.0).
These builds start read-only pending live save testing. Check your team, date and squad and back up your
save before enabling changes for this connection under *Settings → Live in FM*. Xbox console and Cloud
Gaming are unsupported. See the [release notes](docs/releases/v0.2.10.md) for the test scope.

Review and confirm incomplete readings before applying training. You can rotate ball work and add
individual development in Settings. National managers have access to training with international sessions.

## How it works

| Part | What it does |
|---|---|
| Screen reading | Captures the FM window, finds the 17 factor labels with OCR (Apple Vision / Windows OCR) and measures each pie gauge: FM fills it clockwise from 12 o'clock and colours it from red to green. |
| Planner | Uses the 59 training sessions and 99 presets from FM27's own game data (names, weekly limits, effects). It keeps SI's rhythm around matches and allocates the tactical slots by deficit, re-targeting every few weeks. |
| Live module | On macOS a small library that starts with FM (the same approach as [FMSuperScout](https://github.com/mavarobli/FMSuperScout)); on Windows the app reads `fm.exe` directly. It finds the game's objects by their C++ class names and the game's own tables, and only reads or writes when the app asks, after checking the memory still holds what it expects. |

More detail, including memory layouts and file formats: [docs/TECHNICAL.md](docs/TECHNICAL.md).

## Safety

- **Single-player only.** The app never touches online play.
- **Read-only by default on new builds.** On an
  untested build (after an FM patch, until the new layout has been checked) it is read-only until you allow changes
  in Settings.
- **Undo** for every change, and **Back up saves** with one click (`~/Documents/FM27 Trainer/backups`).
- No account or telemetry. The app works offline. **Refresh online** requests GBP rates from frankfurter.dev or open.er-api.com without sending game data.

## Build from source

Requires Rust (stable) and, on macOS, the Xcode command line tools.

```bash
./bundle.sh                # dev build: dist/FM27 Trainer.app for this Mac
./release.sh               # universal app, Developer ID signed, notarised, in a .dmg
cargo run -p fm27-trainer  # run without bundling
```

`release.sh` signs with the first *Developer ID Application* identity in your keychain and notarises when a
`notarytool` profile named `fm27-notary` exists. The GitHub workflow in `.github/workflows/release.yml` builds
the Windows ZIP and Linux Proton package for `v*` tags. The macOS job also runs on tags when `MACOS_CI=true`.
Use `FM27_LOCAL_ONLY=1 ./release.sh` for an ad-hoc local build without notarisation.

Project layout: `app/` (the app: egui UI, OCR, planner, live client), `agent/` (the module that runs inside
FM), `tools/` (scripts for FM's `.fmf` archives and binary JSON), `docs/`.

## Roadmap

- An in-app update check.
- Reading Tactical Effectiveness straight from memory instead of the screen.

## Credits

Research and memory layouts build on the public work of [FMSuperScout](https://github.com/mavarobli/FMSuperScout),
[FMLibreEditor](https://github.com/tozmoz/FMLibreEditor), [fm-lens](https://github.com/IamDejman/fm-lens) and
[fmsave](https://github.com/rhiever/fmsave). Font: [Inter](https://github.com/rsms/inter) (SIL OFL). Icons:
[Phosphor](https://phosphoricons.com) (MIT). See [THIRD_PARTY.md](THIRD_PARTY.md).

## Disclaimer

FM27 Trainer is an independent fan project. It is not affiliated with, endorsed by or connected to Sports
Interactive or SEGA. Football Manager is a trademark of Sports Interactive / SEGA. Use it at your own risk and
keep backups of your saves.

## License

[MIT](LICENSE) © 2026 Sem Hiel
