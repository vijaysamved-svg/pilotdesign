---
title: Report a problem
description: What to include and where to post when PilotDesign misbehaves or crashes.
order: 20
verified: 0.7.1
---

Post in the [issue tracker](https://github.com/storytold/designcraft/issues) or in [Discord](https://github.com/storytold), and attach the log file. The log is the most useful thing you can send after a crash.

## What to include

- Your PilotDesign version and how you installed it (installer, portable, AppImage and so on).
- Your operating system and graphics card.
- What you did, what you expected and what happened.
- The log file `pilotdesign.log`.

## Where the log is

PilotDesign writes `logs/pilotdesign.log` in its settings folder, beside `ui.json` and `prefs.json`.

| System  | Log folder                                                              |
|---------|-------------------------------------------------------------------------|
| Windows | `%APPDATA%\PilotDesign\logs\`                                           |
| macOS   | `~/Library/Application Support/PilotDesign/logs/`                       |
| Linux   | `~/.config/pilotdesign/logs/` (or `$XDG_CONFIG_HOME/pilotdesign/logs/`) |

Each start moves the previous log to `pilotdesign.1.log`, and that one to `pilotdesign.2.log`. The log from a run that crashed survives the next start, so attach `pilotdesign.1.log` if you have restarted since. The file stops growing at 16 MiB.

## More detail in the log

Set the environment variable `RUST_LOG` to `debug` before starting PilotDesign to log more. The default is `info` for PilotDesign's own parts and `warn` for everything else.
