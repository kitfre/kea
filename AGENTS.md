# Public repository

Treat everything committed here as public, including tests, fixtures, snapshots, examples, documentation, and commit messages. Use invented data rather than copying a real session or merely changing its most obvious identifiers.

Use temporary directories for filesystem tests, fictional paths such as `/workspace/demo` for display fixtures, and `example.com` for sample addresses. Keep personal details, machine-specific paths, private hostnames, credentials, and raw logs or transcripts out of the repository. Before committing, check the staged diff and new files (including generated output and images) for accidental disclosures.

# Kea

Kea is a terminal workbench for shared rooms and coding agents, written in
Blood. We're here to work as architects and craftspeople.

- **Paint broadly first.** Sketch the idea, build the smallest end-to-end slice
  that lets us feel it, then use it in a real terminal. Change direction freely.
- **Put the craft where it counts.** Spend time on names, types, who owns what,
  and how the UI feels under your fingers. Prefer a clear data flow over layers
  we might need someday. Delete experiments that don't earn their keep.
- **Keep review light.** Ask what would change the design or block the demo.
  Test those things. Defer exhaustive edge cases, speculative bugs, and production
  security reviews. Flag concrete risks to real data or other people before
  trying something consequential.

## Blood services and layers

- **Swap the outside world, not the application.** At a meaningful I/O boundary,
  define a small typed `service`. Callers declare `needs`; wire a live `layer`
  with `provide` at the app root and a scripted one in tests. Keep raw socket,
  process and FFI access in the live layer. Prefer existing stdlib layers like
  `std.sys.Clock.Test` and `std.sys.MemFs` over new wrappers.
- Keep the real parsing, state transitions and UI in the test path. See
  `src/worker_tests.blood` for a real worker running with scripted Cant and Usage
  sources and a controllable clock. Keep focused integration tests for the
  live adapters. Don't add a service where a plain function will do.

## Kea Projects

In a managed Cant Pi session with attached folders, search live REPL help for
`project.actions`. Use the unique folder name (e.g. `kea`), not a path.
`project.actions` only inspects. Use `project.check`, `project.test` or
`project.build` as needed; each starts immediately without a human prompt.
Call once, then poll `project.result` with the returned `run_id`. Don't
resubmit a running or unconfirmed job. Build does not install or run the
artifact. Use the live guest's bindings; if unavailable, follow the
repository instructions below.

## Blood tooling
This is a Blood package (`package.blood` + `.blood` files).
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after edits (both auto-sync disk).

### Blood upgrades

Every few days, compare `gh release list -R anomalyco/blood --limit 5` with the
pin in `workspace.blood`. Give new releases 12–24 hours for quick patch fixes.
Upgrade in an isolated pooled slot: bump both `workspace.blood` and
`extensions/workspace.blood`, run `blood pkg update`, then preview the release's
`blood rewrite --to ...` migrations before applying. Check `cant/clients/blood`
against the new toolchain. Look for small wins from new idioms and stdlib or
compiler features, then run `blood check`, `blood test` and `blood lint` in both
workspaces.
