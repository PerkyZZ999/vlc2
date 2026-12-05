# Terminology

This file is the source of truth for names in the VLC2 documentation. One concept has one canonical term. The Agent-STE linter reads this file with the command below.

```bash
python3 .agents/skills/agent-ste/scripts/agent_ste_lint.py --glossary docs/terminology.md docs/ README.md AGENTS.md
```

Spelling is American English (`color`, `behavior`, `center`, `gray`, `license`). Identifiers, file names and quoted Figma names keep their own spelling.

## Canonical terms

| Canonical | Do not use | Definition |
| --- | --- | --- |
| mini-player | miniplayer, mini player | The small always-on-top window that plays the current media (`MiniPlayer.qml`) |
| player screen | video screen, playback screen | The screen that shows the video and the control bar (`PlayerScreen.qml`, Figma `Player`) |
| control bar | controls bar, control strip | The bar of playback controls at the bottom of the player screen (`ControlBar.qml`) |
| queue | play queue, now playing list | The ordered media that plays next (`QueuePanel.qml`) |
| playlist | saved queue | A named, saved list of media in the library |
| library | media library | The indexed media and its screens (`vlc2-library`, `LibraryScreen.qml`) |
| folder browser | file browser | The library view that lists folders and their files |
| library beside the player | player browser, side library | The library shown next to the player, as icons or expanded (`PlayerBrowser.qml`, Figma `Player` 187:328) |
| settings window | preferences, options dialog | The window with all settings pages (`SettingsWindow.qml`) |
| settings panel | quick settings | A panel over the video with video, audio or subtitle settings (`SettingsPanel.qml`) |
| music mode | audio mode | The player layout for audio-only media (`PlayerMusic.qml`) |
| onboarding | first-run wizard, welcome screen | The screens on first start (`Onboarding.qml`) |
| hardware decoding | HW decoding, hardware decode | Video decoding on the GPU; the mpv option is `hwdec` |
| private KWin session | sealed session, headless session, private session | The invisible KWin Wayland session that `tools/headless.sh` starts for GUI tests |
| kwin-mcp session | virtual session | The isolated KWin session that the kwin-mcp tools start |
| visual case | visual test | One line of `tests/visual/cases.txt`: a scene, its Figma reference and its limits |
| Figma reference | reference image, reference render | The Figma PNG that a visual case compares against (`tests/visual/figma/`) |
| scene | test screen | A QML file in `qml/Vlc2/Ui/scenes/` that `vlc2 --scene` renders with fixtures |
| app flow | running-app test, GUI flow | One stage of `python tests/app/run.py` |
| bridge | Rust bridge, QObject bridge | A `#[qobject]` type in `vlc2-app` that QML reads (`PlayerBridge`, `LibraryBridge`, `SettingsBridge`, `AppContext`) |
| video item | mpv item | The C++ `MpvVideoItem` that draws mpv's frames in QML |
| slice | milestone, sprint | One step of the roadmap, `S1` to `S9` |
| phase | workflow stage | One step of the greenfield workflow (phase 6 is Implement) |
| work item | ticket, task item | One row of `WORK_ITEMS.md`, `W-001` to `W-0NN` |
| decision | ADR, ADR entry | One entry of `DECISIONS.md`, `D-001` to `D-0NN` |
| gate | quality gate, quality check | A command that must pass before a commit (`rust-tc quick`, `tests/visual/run.sh`) |
| qmllint baseline | lint allowance | `tests/qmllint-baseline.txt`, the finding counts that `tools/qmllint.sh` allows |

## Overloaded terms and the sense used here

The linter reads only the table above. These terms have one sense in this suite.

- **panel** means a panel over the video on the player screen (queue, tracks, playback, settings). A part of the settings window is a `settings page`.
- **track** means an audio, video or subtitle stream of one media file. One song in the library is a `song`.
- **case** means a visual case. A test function is a `test`.
- **session** means a KWin session for GUI tests. One mpv run of a file is a `playback`.

## Approved abbreviations

Expand these on first use in a document, except MVP, QML, GPU and CPU.

- **MPRIS** is the Media Player Remote Interfacing Specification.
- **VA-API** is the Video Acceleration API.
- **AT-SPI** is the Assistive Technology Service Provider Interface.
- **ΔE00** is the CIEDE2000 color difference.
- **MVP** is a minimum viable product.
- **QML** is the Qt Modeling Language.
- **GPU** and **CPU** are the graphics and central processing units.

## Notes

- Add a row before you introduce a new term anywhere in the documentation.
- The canonical form is the form the code uses. If the code and the docs disagree, change the docs.
- A term with two senses is a defect. Rename one sense.
