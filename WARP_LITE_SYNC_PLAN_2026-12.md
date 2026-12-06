# Warp Lite upstream sync plan — 2026-12

Status: **applied** on `warp-lite/sync-2026-12` (2026-12-06). See the "Applied" section below and the [sync report](WARP_LITE_SYNC_2026-12.md). The sections that follow it record the original plan unchanged.

## Scope and provenance

- Fork baseline: `warp-lite/main` at `a33c6debb` (v0.5.9-lite).
- Previous upstream audit point: `c157d411d988176506a4a7278890f626a22413dd` (2026-10-02).
- Upstream audit target: `46ce2b203` (`upstream/master`, 2026-12-06, "Bump Rust toolchain from 1.94.0 to 1.100.1 (#17082)").
- Range `c157d411d..upstream/master`: **304 commits**, each classified in the [inventory](docs/upstream-sync/2026-12-06-commits.json). The inventory uses the October schema (`sha`, `subject`, `paths`, `status`, `reason`, and `local_commits` once implemented) plus planning fields: `decision` (`take` / `adapt` / `exclude`), `wave`, `depends_on`, `index`, `date`.
- Selection rules are unchanged from the August and October syncs. Local terminal, editor, shell, completions, performance, crash, platform, settings and tab fixes are taken. AI/agent behavior, cloud, billing, team, orchestration, remote-control, managed-secrets and new telemetry are excluded. Commits that touch removed modules (auth, code-review diff state, server, session sharing, `warp_tui`, `crates/integration`) are adapted or excluded. Terminal UI core files are never stubbed.

## Summary

| Decision | Count | Notes |
| --- | ---: | --- |
| Take (`planned_import`) | **16** | Clean `cherry-pick -x` expected, small conflicts at most |
| Adapt (`planned_adapt`) | **15** | Partial pick, port to Lite paths, or regenerate (lockfiles, toolchain) |
| Exclude | **273** | 219 AI/cloud, 38 CI/automation/docs, 11 removed backend, 3 not-needed refactors, 2 empty public diffs |

This range is much thinner than October: about 90% of upstream work went into ACP harnesses, pre-warmed sandboxes, agent hooks, Factory, MCP credentials, billing and computer use. The local-terminal yield is 31 commits.

## Notable changes (recommended)

1. **Rename tab/pane focus regression fix** — `dc4442af2` (#16303) then `c75f182d1` (#16294). Lite imported #16138 as `95c107163`, so v0.5.8-lite and v0.5.9-lite ship the bug: the rename editor appears but loses focus. **Highest priority.**
2. **Inline history panic** — `b231216aa` (#14396): fixes "Circular view update" on re-entrant Up/Down in the history menu.
3. **Tab key behavior setting** — `3c5115418` (#16529): Features page always shows "User defined" (the same `to_uppercase()` bug is at `app/src/settings_view/features_page.rs:3463`).
4. **zsh native completions without compinit** — `1645db65c` (#16268): always ends the response, so the filepath fallback works.
5. **`$BASH` points at the real bash** — `063a7643a` (#16520): Dock/Finder launches no longer report `/bin/bash` for Homebrew bash.
6. **Right prompt placement per shell** — `56c715dcc` (#16264): fish/PowerShell RPROMPT flush with the edge.
7. **CLI agent detection** — `6aeacb6ad` (#16675) + `03ceb39cf` (#16723): `codex login status` / `claude auth status` stop flipping the footer into agent mode.
8. **Secret redaction for new key formats** — `9f7afa853` (#17050): `sk-proj-`, `sk-svcacct-`, `sk-admin-`, `sk-ant-admin`. Port into `app/src/terminal/model/secrets.rs`.
9. **Markdown rendered/raw shortcut** — `24e80bea8` (#16413): rebindable Cmd+E / Ctrl+E.
10. **Compile-time reductions** — `783bc3b08` (#16789, −4.7% generated code), `b65097e5d` (#16850, −3.1%), `d8fb04545` (#16788). No behavior change; faster Lite builds.
11. **Windows process spawn** — `ab6d6a880` (#17026): job breakaway only when permitted (fixes "Access is denied (os error 5)").
12. **Dependency security** — zip 2.x → 9 (3 GHSAs, `f2ca97abb`), rustls / rustls-webpki / webpki-roots bumps (`c79019b55`, `edf27fd58`, `686a64a26`), removal of zip 7.2.0 through Candle 0.11.1 (`f8223cef2`).
13. **Rust toolchain 1.92 → 1.100.1** — `f8223cef2` + `46ce2b203`, see below.
14. Optional: **Lightbox zoom/scroll** for images and Mermaid (`087f4b4f5`), and **Muse Code / Antigravity** local CLI agents (`7c3148819`, `f4868ff31`), following the October Grok/Kiro precedent.

## Rust toolchain assessment

Lite still pins **1.92.0** (`rust-toolchain.toml`); October validation also ran on 1.92.0. Upstream went 1.92 → **1.94.0** in `f8223cef2` (#16946) and 1.94 → **1.100.1** in `46ce2b203` (#17082).

**Is the bump required?**

- **1.94 is required** if the zip security work is taken. Candle 0.11.1 cannot compile on 1.92 (x86_64 `__cpuid_count`). Without Candle 0.11.1, `input_classifier` keeps zip 7.2.0 in Lite's `Cargo.lock` (confirmed present).
- **1.100.1 is strongly recommended, not strictly required.** Every upstream commit after 2026-12-06 will be written and linted against 1.100. Staying on 1.94 makes future cherry-picks fail on newer syntax and std APIs. The upstream diff already uses let-chains in `app/build.rs`, which are stable on both 1.94 and 1.100.

**Risks and mitigations**

| Risk | Mitigation |
| --- | --- |
| Cargo 1.100 uses a new build-dir layout (`target/<profile>/build/<pkg>/<hash>/out`). Lite's `app/build.rs::get_build_profile_name` still uses `.ancestors().nth(3)` and will return the wrong profile or panic. | Port the upstream function (prefers `CARGO_FULL_PROFILE`, walks up to `build`, falls back to `PROFILE`) **in the same commit** as the toolchain change. |
| `script/build-warp-lite-app.sh` and release packaging may assume old target paths. | Run a full release build and package after the bump. Grep showed no `target/*/build` assumptions in the script, but the build must still prove it. |
| New rustc/clippy lints (`result_large_err`, `unused_dependencies`, `semicolon_in_expressions_from_non_local_macros` from cfg_aliases 0.2.1) on Lite-only code. | Bump `cfg_aliases` to 0.2.2. Run `cargo clippy --fix` on Lite's tree instead of cherry-picking upstream's 178-file lint diff. Lite does not gate on `-D warnings`, so remaining warnings are not blocking. |
| Some upstream lint hunks target crates Lite deleted (`prevent_sleep`, `serve-wasm`, `integration`, parts of `computer_use`, `warp_tui`). | Adapt as a Lite-local commit with a `(cherry picked from …)` provenance trailer for #17082. Do not apply hunks for missing crates. |
| `tracing-subscriber` `env-filter` was previously enabled only through feature unification from a crate Lite deleted (`app-installation-detection`). | Take the upstream `app/Cargo.toml` feature addition. |
| Local rustup metadata errors (seen in October). | Reuse the October approach: install the verified toolchain in a temporary task directory and do not change global Rust settings. |
| Metal toolchain / Xcode drift. | Same native prerequisites as October (`MetalToolchain` component). |

Recommendation: do 1.94 + Candle first (a checkpoint commit with green checks), then 1.100.1 as a separate commit. If 1.100.1 causes more than a day of Lite-specific churn, ship on 1.94 and defer 1.100.1.

## Risky / escalate list

- **`82e414a95` (#17081), cross-crate re-export removal, 1,851 files** — excluded. There is no runtime value, and Lite's crate graph differs. Side effect: every upstream commit after it uses the new import paths, so **future syncs will see import-line conflicts**. Re-evaluate during the next sync.
- **`46ce2b203` toolchain lint diff** — adapt; do not apply upstream's lint hunks wholesale (see above).
- **`56c715dcc` right prompt** — a trial apply on `warp-lite/main` hit a conflict in `app/src/terminal/input_test.rs` (it also touches `input.rs` and `model/block.rs`). Resolve by hand. Protected core files: minimal edits only, never stubs.
- **`1645db65c` zsh completion** — upstream's regression test lives in the removed `crates/integration`. Lite needs a replacement check: `zsh -n` plus a manual zsh Tab test without `compinit`.
- **`f4868ff31` Antigravity** — depends on pre-range `584b5e453` (#12380, base `agy` detection), which Lite never took. Adapt both or skip both. **User scope decision** (also for Muse `7c3148819`).
- **`087f4b4f5` lightbox zoom** — upstream gates it behind dogfood-only `FeatureFlag::LightboxZoom`. **User decision:** enable it by default in Lite or keep it off.
- **`11a809346` aws-smithy-json CVE** — Lite locks 0.61.9, not upstream's vulnerable 0.62.5. Confirm applicability with `cargo audit` before claiming any remediation.
- **`311762068` rustls post-quantum pin** — low value with no idle network. Take only if `cargo tree` shows no new dependencies.
- **rmcp 0.10 fork** (carried over from October) — still not migrated; no advisory claim.
- **`24e80bea8` Cmd+E** — check for a conflicting Lite keybinding before shipping.
- Session sharing, autoupdate, IAP/staging, Firebase and billing fixes in this range are excluded because those surfaces are disabled or removed in Lite.

## Execution procedure

1. `git fetch upstream origin`; create `warp-lite/sync-2026-12` from the **current `warp-lite/main`** (lesson from the June sync: do not branch from an older point).
2. Apply each wave with `git cherry-pick -x <sha>`. For adapted commits, use `cherry-pick -x -n`, edit, then commit with the `(cherry picked from commit …)` trailer and a note listing the excluded hunks.
3. Run the wave's checks before starting the next wave. Record `local_commits` in the inventory.
4. At the end, write `WARP_LITE_SYNC_2026-12.md` (report) and a validation JSON as in October. Release and README changes are separate.

## Waves

### Wave 1 — toolchain, build, dependency security (8 commits, ~1.5–2 days)

Order: `f8223cef2` (1.94 + Candle) → checkpoint → `f2ca97abb` (zip 9) → lock regenerations `c79019b55` → `edf27fd58` → `686a64a26` (via `cargo update -p … --precise`, not upstream `Cargo.lock`) → `11a809346` (audit first) → `311762068` (optional) → `46ce2b203` (1.100.1, Lite-local adaptation).

Checks after the 1.94 checkpoint and again after 1.100.1:
```
rustc --version
cargo check -p warp --bin warp-oss
cargo check -p warp --bin warp-oss --features warp_platform
cargo test -p repo_metadata -p settings -p warp_completer -p warp_terminal -p warp_editor -p vim -p warp_util --lib
cargo test -p warp --lib --features agent_management_view --no-run
cargo tree -i zip          # expect zip 9.x only, no 7.2.0 / 2.4.2
cargo audit                # if available; record advisories still open
~/.config/ai-workflow/bin/heavy cargo build --release --bin warp-oss
```

### Wave 2 — crash, correctness, compile time (7 commits, ~0.5 day)

`dc4442af2` → `c75f182d1` → `b231216aa` → `783bc3b08` → `b65097e5d` → `d8fb04545` → `ab6d6a880`.

Checks:
```
cargo check -p warp --bin warp-oss
cargo test -p warp --lib -- workspace::view::tests   # rename-focus regressions, context-menu dismissal
cargo test -p warp --lib -- inline_history          # re-entrancy tests
cargo test -p warpui_core --lib
cargo test -p settings --lib
cargo test -p warp --lib -- menu
cargo test -p command --lib                          # Windows tests run only on Windows; note the coverage gap
```

### Wave 3 — shell, completions, CLI agents, redaction (9 commits, ~1–1.5 days)

`063a7643a` → `1645db65c` (adapt) → `56c715dcc` (adapt, resolve `input_test.rs`) → `6aeacb6ad` → `03ceb39cf` → `94abbc17b` → `9f7afa853` (port to `app/src/terminal/model/secrets.rs`) → optional `584b5e453`+`f4868ff31` and `7c3148819`.

Checks:
```
cargo test -p warp_terminal --lib                    # local_tty::shell $BASH tests
cargo test -p warp --lib -- terminal::cli_agent
cargo test -p warp --lib -- terminal::model::secrets
cargo test -p warp --lib -- terminal::input
bash -n app/assets/bundled/bootstrap/bash_body.sh
zsh -n app/assets/bundled/bootstrap/zsh_body.sh
fish -n app/assets/bundled/bootstrap/fish.sh
```
Native: zsh without `compinit` (Tab shows filepaths); Homebrew bash launched from Finder (`echo $BASH`); fish right prompt.

### Wave 4 — UI and settings (3 commits, ~0.5 day)

`3c5115418` → `24e80bea8` → `087f4b4f5` (adapt; flag decision).

Checks:
```
cargo test -p warp --lib -- settings_view
cargo test -p warp --lib -- workspace::view::tests::test_markdown_toggle
cargo test -p ui_components --lib
cargo check -p warp --bin warp-oss --features warp_platform
```
Native: Features page Tab-key dropdown keeps its value after a page switch; Cmd+E on a `.md` file.

### Wave 5 — test-only stabilizers (4 commits, ~0.25 day)

`6398d1e96`, `4b790f5fa`, `51031f387`, `d872f1050` (view_tests hunk only).

Checks: `cargo test -p simple_logger --lib`, `cargo test -p warp --lib -- notebooks`, `cargo test -p warp --lib -- terminal::view_tests`.

### Final gate (~1 day)

Full matrix from Wave 1, `~/.config/ai-workflow/bin/heavy cargo build --release --bin warp-oss`, app packaging, strict ad-hoc `codesign --verify`, and a native macOS smoke test (startup, zsh/bash commands, Unicode/Turkish text, Tab completion, new tab, rename tab via the context menu). Then the project's final review gate.

## Effort estimate

| Wave | Commits | Estimate |
| --- | ---: | --- |
| 1 Toolchain / deps | 8 | 1.5–2 days (most uncertainty: 1.100 lints on Lite-only code, build-dir layout) |
| 2 Crash / compile time | 7 | 0.5 day |
| 3 Shell / completions / agents | 9 | 1–1.5 days (more with both optional CLI agents) |
| 4 UI / settings | 3 | 0.5 day |
| 5 Tests | 4 | 0.25 day |
| Final gate + report | — | 1 day |
| **Total** | **31** | **≈ 4.5–6 working days** |

## User decisions (2026-12-06)

1. Toolchain: go to 1.94 first (green checkpoint), then 1.100.1 in a separate commit, including the `app/build.rs` `get_build_profile_name` fix.
2. Optional CLI agents: take both Muse Code (`7c3148819`) and Antigravity (`f4868ff31`), together with the pre-range base `agy` detection `584b5e453`.
3. Lightbox zoom (`087f4b4f5`): enabled by default in Lite.

## Applied (2026-12-06)

Branch `warp-lite/sync-2026-12`, created from `warp-lite/main` at `a33c6debb`. Nothing was pushed, tagged, released or merged.

- **25 of 31 selected commits backported** (7 imported as-is, 18 adapted), plus the pre-range prerequisite `584b5e453`. Local commit mappings are in the [inventory](docs/upstream-sync/2026-12-06-commits.json) (`local_commits`).
- **6 skipped:**
  - `11a809346`: Lite is not on the vulnerable aws-smithy-json.
  - `b65097e5d`: Lite's `menu.rs` diverges; compile-time only.
  - `6aeacb6ad`: no `WarpTui` in Lite.
  - `94abbc17b`: Lite's Codex plugin manager is a stub.
  - `4b790f5fa`: no logger rotation in Lite.
  - `d872f1050`: target tests absent in Lite.
- User decisions applied:
  - 1.94.0 checkpoint (`38e2af1e1`…`adca6fc7b`), then 1.100.1 in `0178fffde` with the `app/build.rs` profile fix. `rust-toolchain.toml` is `1.100.1`.
  - Antigravity and Muse Code taken.
  - Lightbox zoom enabled by default through the new `lightbox_zoom` default Cargo feature.
- Differences from the plan:
  - `56c715dcc` applied without the expected `input_test.rs` conflict.
  - `311762068` needed no lock change.
  - The `env-filter` feature from `46ce2b203` was not needed (Lite's app has no `tracing-subscriber`).
  - `cargo audit` went from 62 to 29 vulnerabilities.
- Every wave passed `cargo check -p warp --bin warp-oss` with default features and with `--features warp_platform`, and so did the final commit.
- Two test-isolation commits were added:
  - `33d9f13e4`: adapts one inline-history assertion to Lite's harness.
  - `2f843b77f`: scopes a leaked `AgentView` flag in footer tests.
- **Still open (final gate):** release build, packaging, signing, native macOS smoke test and the native checks listed in Waves 3–4, then the project's review gate.
