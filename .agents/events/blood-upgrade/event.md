---
name: blood-upgrade
description: Check for a settled Blood compiler release, port Kea + extensions in an isolated slot, and leave a verified upgrade ready to review and land.
delivery: slot
cron: "0 8 * * 2,4"
timezone: America/Los_Angeles
skip_if_unchanged: false
post_on: findings
---

Upgrade this Blood workspace (`workspace.blood` and `extensions/workspace.blood`) to the target Blood release reported in the observed preflight `facts` (`facts.target`, falling back to the latest settled stable Blood compiler tag matching `^v[0-9]+\.[0-9]+\.[0-9]+$` from `gh release list -R anomalyco/blood --limit 100` — ignoring package/tool releases like `blood-tools-*` — if `facts` are absent):

1. Install the target Blood toolchain with `blood toolchain install <version>` if not already present, without changing the host's `blood toolchain default`. Use `BLOOD_TOOLCHAIN=<version>` for all Blood commands in this slot.
2. Read the release's `UPGRADE.md` (and `api-diff.txt` if present) under `~/.blood/toolchains/v<version>/share/migrations/`.
3. Update `workspace.blood`, `extensions/workspace.blood`, `README.md`, and `extensions/README.md` to the new version, then run `BLOOD_TOOLCHAIN=<version> blood pkg update`.
4. Preview and apply any official `BLOOD_TOOLCHAIN=<version> blood rewrite --to ...` migrations, then port any remaining compiler, ownership, or stdlib changes across `.`, `gui` (if present), `extensions/sdk`, and `extensions/bridge`.
5. Look for small, high-signal wins from new idioms, stdlib APIs, or `blood lint` checks without introducing noisy churn.
6. Audit Linux native GUI capabilities in `pkg/ui`, `pkg/ui.app`, and `pkg/ui.desktop` (check `UPGRADE.md`, `api-diff.txt`, and the fetched `pkg/ui` docs/sources if `gui/` is present):
   - `ui.desktop` on Linux: OS notifications, native file dialogs, image/file clipboard, credentials, or taskbar/dock badges (previously `Unsupported` on Linux).
   - `pkg/ui` Linux backend: `QUAD_FROST` / backdrop blur on `wgpu`, `wgpu-native` version or library/header requirement changes, Wayland/X11 clipboard/IME/fractional-scaling/window-icon support, native multi-span rich-text or selection primitives, and `Runner.font` slant/Fontconfig support.
   - Adopt trivial safe wins if straightforward; otherwise list newly available Linux GUI capabilities clearly in the upgrade report so we can pick them up in Kea GUI.
7. Verify `python3 scripts/gen-book.py --check`, `BLOOD_TOOLCHAIN=<version> blood check`, `BLOOD_TOOLCHAIN=<version> blood test`, `(cd extensions && BLOOD_TOOLCHAIN=<version> blood check && BLOOD_TOOLCHAIN=<version> blood test)`, and `BLOOD_TOOLCHAIN=<version> blood lint`. If `gui/` is present, also verify `(cd gui && BLOOD_TOOLCHAIN=<version> blood check && BLOOD_TOOLCHAIN=<version> blood test && BLOOD_TOOLCHAIN=<version> blood lint)` and confirm root `package.blood` stays free of GPU dependencies.
8. Commit cleanly in this pooled slot (`jj describe -m "chore(blood): upgrade workspace to Blood <version>"` and `jj new`). Do not push, install `~/.local/bin/kea`, or change the host default toolchain. Report a concise summary of what changed, verification counts, any Linux `pkg/ui` / `ui.desktop` additions or `wgpu-native` requirement changes, and notable new Blood features.
