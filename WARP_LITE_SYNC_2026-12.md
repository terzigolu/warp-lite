# Warp Lite upstream sync — 2026-12-06

## Scope and provenance

This is the source audit for the December 2026 sync, prepared on `warp-lite/sync-2026-12` for later integration into `warp-lite/main`. It was released as v0.5.10-lite after the release gate described at the end.

- Fork baseline: `a33c6debb0e9aed8a8abedfe4d325741050a62ec` (v0.5.9-lite).
- Previous upstream audit: `c157d411d988176506a4a7278890f626a22413dd` (2026-10-02).
- Current upstream audit: `46ce2b203bfefa4fb11b05abffcca2dc1d22f07f` (2026-12-06).
- **304 upstream commits** reviewed (see the [plan](WARP_LITE_SYNC_PLAN_2026-12.md)). Of the 31 selected for import or adaptation, **25 were backported** (7 imported as-is, 18 adapted) and **6 were skipped** with reasons below. The other 273 stay excluded as planned.
- One pre-range prerequisite, `584b5e453b566ebe212b57c5632cf86d97109e5c` (base Antigravity `agy` detection), was imported so that `f4868ff31` could be adapted.

This is a selective backport, not an upstream merge. Upstream commits are applied with `git cherry-pick -x`. Every adapted commit carries the `(cherry picked from commit <sha>)` line and a `Warp Lite note:` that lists what was changed or left out. The [inventory](docs/upstream-sync/2026-12-06-commits.json) records every source commit, its decision, its reason, and the local commit mapping.

## Included changes

- **Toolchain:** Rust 1.92.0 → 1.94.0 (green checkpoint) → **1.100.1**. Also includes Candle 0.11.1 and an edition-2021 `app/build.rs` profile lookup that works with Cargo 1.100's new build-dir layout.
- **Dependency security:** zip 2.4.2/7.2.0 → 9.8.1; rustls 0.23.46, rustls-webpki 0.103.16, webpki-roots/root-certs 1.0.10; h2 0.4.16, url 2.5.9, crossbeam-epoch, libz-sys, quick-xml 0.41, rkyv 0.8.17, tokio 1.51.6 and others. rustls now prefers the aws-lc-rs provider with post-quantum key exchange.
- **Tab rename focus regression** (shipped in v0.5.8/v0.5.9-lite): upstream's revert plus the guarded fix, with 4 regression tests.
- **Inline history panic:** "Circular view update" on repeated Up/Down in the history menu.
- **Compile time:** one shared `warpui_core` spawn path, and shared settings storage code per value type.
- **Windows:** job breakaway is requested only when the current Job Object permits it.
- **Shell:** `$BASH` points at the bash binary that was actually executed; zsh native completions always end their response; right prompt uses shell defaults.
- **CLI agents:** `claude auth …` and `codex login/logout` no longer flip the footer into agent mode. Antigravity (`agy`/`antigravity`) and Muse Code (`muse`) are recognized local CLI agents, following the October Grok/Kiro precedent.
- **Secret redaction:** `sk-proj-`, `sk-svcacct-`, `sk-admin-` and `sk-ant-admin` key formats.
- **UI:** the Features page Tab-key setting no longer always shows "User defined"; rebindable Cmd+E / Ctrl+E toggles Markdown rendered/raw view; the lightbox image viewer has zoom and two-axis scroll, **on by default in Lite**.
- **Test stabilizers:** notebook layout wait; Windows clipboard scenarios in one sequential test.

Lite remains a local terminal. AI, cloud and telemetry product behavior stays disabled:
- The new `CLIAgentType::Antigravity` and `CLIAgentType::Muse` variants only keep the existing match exhaustive. Telemetry sending is still off.
- No plugin manager or hook writer was added for the new agents.
- No cloud URL changed.
- Terminal core files (`terminal/view.rs`, `input.rs`, `block_list_element.rs`, `terminal/model/*`, `local_tty/terminal_manager.rs`) received only the minimal upstream hunks. None were stubbed.

## Validation

Validation ran on Apple Silicon macOS (Darwin 25.6) with Rust 1.100.1. A verified official toolchain was installed in a temporary task directory to work around rustup metadata errors; global Rust settings were not changed. Xcode's MetalToolchain component had to be reinstalled after the Xcode update for native compilation.

| Check | Result |
| --- | --- |
| `cargo check -p warp --bin warp-oss` | Passed after every wave and at the final commit |
| `cargo check -p warp --bin warp-oss --features warp_platform` | Passed after every wave and at the final commit |
| 1.94.0 checkpoint (`38e2af1e1` … `adca6fc7b`): both checks above | Passed |
| `cargo test --lib` for repo_metadata, settings, vim, warp_completer, warp_editor, warp_terminal, warp_util | **1,023 passed; 9 ignored** |
| `cargo test --lib` for warpui_core, command, ui_components, simple_logger | **313 passed; 7 ignored** (295 + 11 + 4 + 3) |
| Selected application tests, final combined run (`--features agent_management_view`) | **787 passed; 2 failed; 1 ignored** (described below) |
| `cargo check -p command --target x86_64-pc-windows-msvc --tests` | Passed |
| Bash/zsh/fish bootstrap syntax (`bash -n`, `zsh -n`, `fish -n`) | Passed |
| `cargo tree -i zip` | zip 9.8.1 only |
| `cargo audit` (advisory DB 2026-12-05) | 62 → **29** vulnerabilities; the remaining ones are listed below |
| `git diff --check a33c6debb HEAD` | Clean |
| rustfmt (each crate's own edition) on touched files | Only hunks that also fail in the baseline remain |
| `cargo build --release --bin warp-oss`, packaging, native smoke test | **Not run** (final gate) |

The application filters were `terminal::cli_agent`, `terminal::input`, `local_tty::shell`, `terminal::view::use_agent_footer`, `terminal::view::tests`, `terminal::model::secrets`, `workspace::view::tests`, `notebooks::`, `markdown`, `settings_view` and `lightbox`. Both remaining failures were already documented in October and do not involve changed code:

- `workspace::view::tests::test_switch_focus_panels` expects the disabled AI panel to receive focus.
- `terminal::input::tests::test_ai_context_menu_closes_when_space_immediately_after_at_symbol` expects the disabled AI context menu.

A separate baseline test executable was not run for these two. `agent_management_view` was used only to compile existing test fixtures and was not added to product defaults.

New and ported tests, each failing before its fix where noted:
- Rename focus guard: 4 tests.
- Inline history re-entrancy: 2 tests; both fail with "Circular view update" against the pre-fix `input.rs`.
- `$BASH` pin: includes a real PTY bash run.
- CLI agent auth-command exclusion: 4 tests; 3 fail without the fix.
- Secret redaction: 3 tests.
- Antigravity and Muse: registry, listener and submit-strategy tests.
- Markdown toggle: binding, notebook and workspace tests.
- Lightbox viewport: 4 tests.
- Windows job-limit helper: 2 tests (type-checked only).

Known flaky behavior. Neither item was introduced by this branch, and both are left as-is:
- `notebooks::file::tests::test_load_before_session` resolves `../README.md` against the process working directory. `Workspace::new` calls `terminal::platform::init()`, which changes that directory to `$HOME`. The test therefore fails when it shares a process with tests that create workspaces. It passes when run alone or with only `notebooks::`.
- `settings` `macros_tests::test_save_and_load_lifecycle` failed once in about 16 runs. It is not `#[serial]` but reads the process-global `SETTINGS_FILE_ENABLED`, which serial tests toggle. The backend selection logic is identical to the baseline.

One related isolation bug was fixed (`2f843b77f`). Two `use_agent_footer` tests enabled `FeatureFlag::AgentView` globally and never reset it. That made `test_terminal_model_isnt_leaked` fail whenever both test groups ran in one process. They now use the scoped override guard.

Residual `cargo audit` findings, out of scope for this sync:
- actix-http 3.11.0 / actix-web 4.10.2
- crypto-bigint 0.5.5
- h2 0.3.27
- libsqlite3-sys 0.33.0
- openssl 0.10.78
- quick-xml 0.37.4
- quinn-proto 0.11.14 / quinn-udp 0.5.13
- rustls 0.21.12 / rustls-webpki 0.101.7 (legacy dependency edges)

No aws-smithy advisory applies to Lite.

Not validated:
- Release build, packaging, signing and installed native smoke test.
- Native checks from the plan: zsh Tab without `compinit`, Finder-launched Homebrew bash `$BASH`, fish right prompt, Features page Tab-key dropdown, Cmd+E on a `.md` file, lightbox zoom.
- Windows, Linux and WSL runtime.
- The full application test suite.
- `cargo check -p warpui --target x86_64-pc-windows-msvc --tests` fails in `crates/warpui/src/rendering/wgpu/resources_tests.rs` (`AdapterInfo` field mismatch). That file and the wgpu lock entries are unchanged from the baseline; the clipboard test file reported no errors.

Full clippy or `-D warnings` success is not claimed.

## Deliberately excluded or held

- AI/agent, cloud, billing, team, orchestration, remote-control, managed-secrets and new telemetry work (219 commits), and CI/automation/docs (38), remain excluded as planned.
- `82e414a95` (cross-crate re-export removal, 1,851 files) is excluded. Future upstream commits will use the new import paths, so expect import-line conflicts in the next sync.
- Upstream's 178-file lint diff from `46ce2b203`, its `tracing-subscriber` `env-filter` addition (Lite's app has no `tracing-subscriber`) and its ipc move were not applied.
- Upstream's lightbox flag stays dogfood-only in `DOGFOOD_FLAGS`. Lite enables it through its own default `lightbox_zoom` Cargo feature.

## Skipped selected commits

| Upstream | Change | Reason |
| --- | --- | --- |
| [11a809346](https://github.com/warpdotdev/warp/commit/11a809346) | aws-smithy-json CVE bump | Lite locks 0.61.9, not the vulnerable 0.62.5; `cargo audit` reports no aws-smithy advisory for Lite. No remediation claimed. |
| [b65097e5d](https://github.com/warpdotdev/warp/commit/b65097e5d) | Menu compile-time reduction (#16850) | Lite's `menu.rs` diverges from the upstream pre-image (2024-edition imports, cloud-mode dropdown #13875, auth secret deletion), and the pick produced 17 conflicts. It is compile-time only with no behavior change. |
| [6aeacb6ad](https://github.com/warpdotdev/warp/commit/6aeacb6ad) | CLI agent detection (#16675) | Lite has no `CLIAgent::WarpTui` and no `matches_command`. |
| [94abbc17b](https://github.com/warpdotdev/warp/commit/94abbc17b) | Codex plugin manager change | Lite's `CodexPluginManager` is a stub (minimum version 0.0.0, no auto-install or update; native notifications only). |
| [4b790f5fa](https://github.com/warpdotdev/warp/commit/4b790f5fa) | Logger rotation test race (#16791) | Lite's `simple_logger` has no rotation support or rotation tests. |
| [d872f1050](https://github.com/warpdotdev/warp/commit/d872f1050) | Windows timing-sensitive tests (#17051) | Neither target test exists in Lite's `terminal/view_test.rs`. The shared-session and `warp_search_core` files are absent. |

## Imported upstream sources

Wave 1 — toolchain and dependencies:

| Upstream | Change | Local commits |
| --- | --- | --- |
| [f8223cef2](https://github.com/warpdotdev/warp/commit/f8223cef2d167a5858bf233df8a1fb6f74537fa5) | Rust 1.94.0 and Candle 0.11.1 (adapted; let-chain hunks and warp_server_client excluded) | `38e2af1e1` |
| [f2ca97abb](https://github.com/warpdotdev/warp/commit/f2ca97abb213e9484ea1c8ee3aea23929f546507) | zip 9 (adapted; MCP/agent_sdk/native_tests hunks excluded) | `a0c61ca8f` |
| [c79019b55](https://github.com/warpdotdev/warp/commit/c79019b55ab8273b2c845093ab11dd9007a9f066) | rustls 0.23.45 (lock regenerated with `--precise`) | `11c2fe0bc` |
| [edf27fd58](https://github.com/warpdotdev/warp/commit/edf27fd58c0ae4051506bcbb5938ecea07638e04) | rustls-webpki and webpki roots (lock regenerated) | `25076cc86` |
| [686a64a26](https://github.com/warpdotdev/warp/commit/686a64a2663d9d9b19414cb287b03f0f15cbdffd) | November RustSec patches (crates present in Lite; rmcp/lru/ctutils not taken) | `0f38dfa8f` |
| [311762068](https://github.com/warpdotdev/warp/commit/3117620686582cdc898cb7b107fd798db1c78014) | rustls aws-lc-rs with post-quantum preference (no lock change) | `adca6fc7b` |
| [46ce2b203](https://github.com/warpdotdev/warp/commit/46ce2b203bfefa4fb11b05abffcca2dc1d22f07f) | Rust 1.100.1, Lite-local recreation (see note below) | `0178fffde` |

Note on `0178fffde`:
- `app/build.rs` now prefers `CARGO_FULL_PROFILE`, walks up to the `build` directory, and falls back to `PROFILE`. This replaces `.ancestors().nth(3)` and avoids let-chains, so it compiles under edition 2021.
- `cfg_aliases` is 0.2.2.
- The unused `prost-build` and `tempfile` app build-dependencies were removed.
- Cargo 1.100 re-resolved a few existing lock edges: `windows-sys` 0.52 → 0.59 and `itertools` 0.10 → 0.11 in the `arborium`, `bindgen` and `colored` entries.

Wave 2 — crash, correctness, compile time:

| Upstream | Change | Local commits |
| --- | --- | --- |
| [dc4442af2](https://github.com/warpdotdev/warp/commit/dc4442af2aefe2104c2f9ec4f39caee07b5fb363) | Revert tab context-menu focus restore (#16303) | `6d7d7cf5b` |
| [c75f182d1](https://github.com/warpdotdev/warp/commit/c75f182d193a8707bbbbc0cf545c6864c3c4fb3a) | Preserve tab rename focus from context menus (#16294) | `b9e34b2cc` |
| [b231216aa](https://github.com/warpdotdev/warp/commit/b231216aae4a7442a3641f246651b37defd4516e) | Defer inline history navigation (#14396) | `b717071a5`, `33d9f13e4` |
| [783bc3b08](https://github.com/warpdotdev/warp/commit/783bc3b0810ac79d9d802be1d8fd681beb24c3bc) | Shared warpui_core spawn path (#16789; adapted to Lite's `AnyView`) | `f7366cc1a` |
| [d8fb04545](https://github.com/warpdotdev/warp/commit/d8fb0454567ce63eefaffa4d1d43673500552821) | Shared settings storage code (#16788; adapted) | `ad1a4d960` |
| [ab6d6a880](https://github.com/warpdotdev/warp/commit/ab6d6a880f7a0e7aa48bbedf80e88da92679f23d) | Windows job breakaway only when permitted (#17026; crates/command only) | `2c2c36cea` |

Wave 3 — shell, completions, CLI agents, redaction:

| Upstream | Change | Local commits |
| --- | --- | --- |
| [063a7643a](https://github.com/warpdotdev/warp/commit/063a7643a5e9669cbad80a0a8719ab19a7e2bbe9) | Pin `$BASH` to the executed binary (adapted) | `08e40a8eb` |
| [1645db65c](https://github.com/warpdotdev/warp/commit/1645db65cce391d4c4992b50f2672db53b01d9e7) | zsh native completion responses (zsh_body.sh only) | `7b947bb64` |
| [56c715dcc](https://github.com/warpdotdev/warp/commit/56c715dccb5a23ee327031e0574ba6595cd1279c) | Right-prompt placement (#16264) | `04827bcbc` |
| [03ceb39cf](https://github.com/warpdotdev/warp/commit/03ceb39cf8a7acc638388ac4bf8828c3d22757e3) | Exclude Codex/Claude auth commands from agent detection (adapted) | `835b7d29a` |
| [9f7afa853](https://github.com/warpdotdev/warp/commit/9f7afa853e3a01349810e42c4c1e537bfc41b6df) | Secret redaction key formats (adapted) | `a86201713` |
| [584b5e453](https://github.com/warpdotdev/warp/commit/584b5e453b566ebe212b57c5632cf86d97109e5c) | Antigravity `agy` detection (#12380, pre-range prerequisite) | `b7c2a8d14` |
| [f4868ff31](https://github.com/warpdotdev/warp/commit/f4868ff31bd1a84c1752077000ada0500de336bc) | Antigravity listener and rich input (#16373; `prompt_required` not applied, as Lite has no `NeedsInput` event) | `c68fcdb3a` |
| [7c3148819](https://github.com/warpdotdev/warp/commit/7c314881924323616defd7210cedd27e1bd6b64d) | Muse Code CLI agent (#15999; applied by hand) | `4dba5d2f3` |

Wave 4 — UI and settings:

| Upstream | Change | Local commits |
| --- | --- | --- |
| [3c5115418](https://github.com/warpdotdev/warp/commit/3c511541817bc825a0e6ecac9e2a32d4fb1631c3) | Tab key behavior "User defined" fix (#16529) | `44660af6c` |
| [24e80bea8](https://github.com/warpdotdev/warp/commit/24e80bea838421cb6523cd22423e05ea3862291b) | Markdown rendered/raw shortcut (#16413; Markdown-only context, presenter responder chain in test) | `70a111517` |
| [087f4b4f5](https://github.com/warpdotdev/warp/commit/087f4b4f57785595cdd69722478ab972e5860d0d) | Lightbox zoom and scroll (#17021; default on in Lite) | `239ad189b` |

Wave 5 — test stabilizers:

| Upstream | Change | Local commits |
| --- | --- | --- |
| [6398d1e96](https://github.com/warpdotdev/warp/commit/6398d1e96d56e6e81c561cc3ebfc612c783f7dae) | Wait for notebook layout before command dispatch test (#16271) | `976317386` |
| [51031f387](https://github.com/warpdotdev/warp/commit/51031f387aaf28ddb612fa3d1c4290d99acaf6ef) | Windows clipboard scenarios in one sequential test (#16906) | `c0767d4c8` |

Lite-only commits: `756ae4d90` (plan and inventory), `33d9f13e4` (inline history test adaptation), `91414885a` (rustfmt of touched lines), `2f843b77f` (footer test flag isolation), plus this report commit.

## Release gate (v0.5.10-lite)

- An independent Codex review of `a33c6debb..b1706970f` found one issue: CLI agents launched by full path were not detected. It is fixed in `5e627bc65` with regression tests. A delta review of both fixes found no further issues.
- The final-gate test run found a flaky `$BASH` spawn test. The root cause was a real race: macOS `/bin/bash` 3.2 sizes an rcfile by `fstat`, so a process-substitution rcfile could be read empty or truncated under load. `12f22ef55` passes the rcfile as a here-string on fd 3 instead. Verification: 0 failures across 36 + 30 parallel stress runs and 45 solo runs, and a manual `/bin/bash` 3.2 check showed that the rcfile is read and fd 3 is closed.
- **Known gap:** the subshell and SSH bootstrap scripts (`bash_body.sh`, `zsh_body.sh`, `fish.sh`) still use `--rcfile <(echo ...)`. They are tracked separately.
- The final gate re-ran the test matrix with unchanged results and compared it against the `a33c6debb` baseline:
  - There are no new failures.
  - `test_terminal_model_isnt_leaked` now passes.
  - The optimized release build passed.
  - A native macOS smoke test passed.
  - At idle there were no outbound connections; the app only listens on 127.0.0.1:9277.
