# codexs: normal launch and status-line configuration

`codexs` opens the modified Codex CLI with the local ccstatusline footer.
`codexs-statusline` opens the **existing ccstatusline configuration TUI** for a separate Codex config: the same item editor, colors, gradients, separators, labels, number formats, Powerline controls and import/export screens.

The interactive Codex editor requests the terminal tab title `codexs-statusline`; its visible header remains `codexs-statusline | v1.0.0`. The title request is limited to interactive Codex output, so normal Claude output, piped formatter output and version diagnostics retain their existing behavior.

Multiline footer support is explicitly deferred to the next task. The current native binary keeps the first nonempty rendered line. Extra configured lines stay saved and editable for that future task; their absence from the live footer does not indicate lost settings.
Both commands are intended to work from any directory for the current Windows user once their shim directory is on the user PATH. Neither changes the starting directory. The official `codex` command remains independent.


## Signed-update mode: prepared, not enabled

The automatic-update work prepares a separate installation mode. Its pinned native candidate is Codex CLI **0.166.0**; product and upstream formatter versions remain independent. The source-HEAD prototype instructions below still describe the older **0.162.1** installer. Updating the official `codex` command does not update either modified binary.

Signed production publication and enrollment are not enabled yet. Release-bundle acceptance, signing setup, remaining manual observations and one explicit enrollment approval are still required. Running the synthetic suites does not install these commands on this machine.

Task 9 prepares the distribution without rebuilding unchanged accepted native source. The packager preserves the complete native/helper layout, formatter distribution and ESM metadata, licenses and operational update modules. It produces a bounded ZIP with a sorted file inventory and separate archive/file hashes. The reviewed enrollment entry and bootstrap are packaged separately; routine version archives cannot replace the pinned bootstrap.

Acceptance collection verifies completed run/job attempts, exact controller/native/formatter identities, the selected job's artifact upload and digest, and actual nonzero successful suite outcomes. Pre-bundle evidence deliberately omits bundle acceptance. Final evidence must identify the exact archive tested by the completed bundle job. These packaging APIs and synthetic checks do not replace the pending hosted formatter build, real extracted-bundle smoke, publication or installation gates.

Task 9 uses three separate completed workflow runs. This avoids having a running job certify its own final conclusion:

| Scope | Work performed | Output |
|---|---|---|
| `formatter` | Quick checks and pinned formatter lint/full tests/build in parallel | Acceptance logs and complete formatter distribution |
| `bundle` | Verify completed evidence; reuse the accepted native artifact; authenticate matching npm packages; assemble and test the extracted distribution | Bundle receipt and unsigned bundle/enrollment drafts |
| `evidence` | Verify the completed bundle run and exact archive bytes against all earlier acceptance | Complete evidence sidecar and archive identity |

Each scope requires immutable `candidate_sha`, `baseline_sha`, `formatter_sha`, stable `source_version` and `formatter_version`, and a unique `validation_id`. Bundle/evidence also take stable `product_version` (default `1.0.0`) and `evidence_request`, a JSON object of at most 16 KiB. Bundle requests contain exactly `runs` and `formatter_artifact`; evidence requests additionally require `bundle_artifact`. Artifact IDs are positive integers. Each run locator contains `scope`, `repository`, `run`, `attempt`, `job`, `artifact`, `controller_sha` and `validation_id`; the build locator additionally requires `binary_artifact`. Bundle requests include quick, feature, full, config, build and formatter locators; final requests also include bundle. Use actual completed run/job/artifact identities, never the current pending run or guessed acceptance counts.

The collection jobs have only `contents:read` and `actions:read`. They do not compile Rust, publish releases, receive production signing keys or install on a real user profile. GitHub credentials are removed from the preparation process environment before package tools or candidate executables start. Registry inputs use fixed HTTPS routes, verified SHA512 integrity and the Windows-provided archive tool; package lifecycle scripts are never run. All vendor files and supplied notices are retained, including code-mode and voice resources.

Quick, formatter and bundle evidence must come from the same trusted controller revision as the collecting workflow. Native reuse additionally permits the four exact previously reviewed historical job/artifact locators recorded in the controller; dispatch JSON cannot approve another controller revision. Cargo evidence must show the canonical scope invocation, and full/config summaries must have zero filtered-out cases. The bundle receipt binds the canonical pre-evidence digest and the exact formatter distribution artifact. Final collection rejects a different successful same-source run or product version rather than attributing the tested archive to those other inputs.

The bundle job exercises the extracted enrollment package with an ephemeral test key, private synthetic settings/profile sentinels, real offline native smoke, both `.ps1`/`.cmd` version launchers and formatter privacy/width checks. Its provisional signed test envelope is confined to owned runner scratch and is not a release artifact. Only measured successful bundle totals enter final evidence after that run completes. The final sidecar retains the native binary, formatter distribution and tested draft artifact references. Initial production signing, activation and global enrollment remain later explicit gates.

Expired or mismatched native artifacts block reuse. A private cached download cannot substitute for an expired hosted artifact; obtain separately authorized hosted build evidence if reuse is no longer available. Scope selection skips all Cargo jobs in these three modes, while existing native validation scopes keep their current resource guards.

The reviewed enrollment package provides this interface:

`Invoke-CodexsEnrollment -Bundle <zip> -Manifest <release.json> -Signature <release.sig> -PublicKey <public-key.pem> -NodePath <node.exe> -SettingsPath <existing-settings.json> [-Install]`

Without `-Install`, enrollment validates the signed inputs and reports the proposed installation, shim directory, versions and public-key fingerprint without writing installation files, settings, shims or PATH. With the separately approved switch, it stages and probes the bundle before replacing owned files. Unowned commands, incompatible or missing settings, an already enrolled installation, and running executables from an old installation block replacement. Failed replacement restores the previous installation and all owned shims; a recovery failure retains backups and reports `ENROLL_RECOVERY_REQUIRED`.

Close existing prototype sessions before enrollment and keep those commands closed until enrollment finishes.

Enrollment holds a separate OS lease at the installation root plus `.enroll.lock` throughout staging and activation. Before replacement it flushes a bounded `.enroll.json` recovery journal beside the root, including old/new bytes for all four managed shims. If installation is interrupted, rerun the same reviewed installer with the same destinations and Node path. It can restore the old installation or finish an already committed, fully verified activation without the original downloaded assets. A pending journal blocks normal launch; changed ownership or unknown shim bytes require maintenance and are preserved. Keep the journal, backups and failed tree until recovery succeeds; do not delete the lease by process age.

The client requires Windows x64, PowerShell 5.1, Node 22 or newer at the explicitly selected path, and at least 8 GiB free disk for staging. It does not require Git, gh, npm, Bun, a source checkout or the official Codex installation. Enrollment does not install prerequisites or change execution policy.

The managed layout is:

- `%LOCALAPPDATA%/codexs/bootstrap/`: pinned verifier, protocol, inventory verifier, public key and bounded local configuration. Routine releases cannot rewrite this bootstrap.
- `%LOCALAPPDATA%/codexs/versions/<release-id>/`: immutable, authenticated native executable, matching helper tree, complete formatter and operational update code.
- `%LOCALAPPDATA%/codexs/current.json`: atomically replaced release pointers and update/replay state; its named backup is the only pointer-recovery source.
- `%USERPROFILE%/.local/bin/`: managed `codexs.cmd`, `codexs-statusline.cmd` and their PowerShell `.ps1` companions. PowerShell selects the companions for extensionless commands, avoiding batch-path variable expansion. CMD callers use normal CMD quoting/escaping, including escaping literal exclamation marks when caller delayed expansion is enabled.
- Existing explicitly approved settings outside immutable releases. Unknown settings and saved extra lines are preserved. No Claude hooks or credentials are imported.

The CMD files contain only ASCII and call their PowerShell companion, which decodes the pinned Node path. This preserves Unicode executable paths under non-UTF8 CMD code pages without changing execution policy or the caller's code page. The live footer uses a short Node command with session-pinned paths and inherited byte streams; it avoids a PowerShell startup on every refresh.

The commands preserve the caller directory, forwarded arguments, ordinary authentication environment and child exit status. CLI launch adds its managed footer option before user arguments, so a later user `-c` retains precedence. CLI and editor pin one complete release for their lifetime; a running session is never switched to another formatter or helper tree.

Normal launches may start a hidden background check, at most hourly. Network access does not delay foreground startup. A verified download becomes ready and is adopted by a subsequent normal launch. Offline/rate-limited checks, incompatible bootstrap/Node/settings versions, low disk or rejected candidates retain the working release. Old immutable releases are retained; automatic garbage collection is deferred.

Standalone `codexs --version`/`-V` prints `codexs <product> (Codex CLI <upstream>)`; the editor prints `codexs-statusline <product>`. These are local read-only diagnostics and do not need a settings file or start update workers.

Only exact `codexs update-status` and `codexs rollback` are reserved launcher commands. Status is read-only and includes current/previous/ready identities, independent product/native versions, scheduling state and the last bounded check reason/timing. Missing or invalid optional check diagnostics report `STATUS_UNAVAILABLE` without echoing their contents or repairing files. Check diagnostics contain no payloads, credentials, session identifiers or environment dumps.

Explicit rollback changes only managed version state, rejects the rolled-back release and retains the highest verified sequence. Prelaunch verification can recover through an independently authenticated predecessor. An arbitrary native nonzero exit or cancellation is returned as-is: it never automatically restarts or replays a conversation. Binary rollback does not restore shared upstream authentication/history/configuration data or reverse upstream data migrations.

The quick gate requires a successful per-file Node summary with executed cases for every discovered suite, plus one positive zero-failure receipt from each PowerShell suite. Empty or skipped-only required suites fail even when their neighbors pass. The signed-mode preparation is verified with recursively discovered Node tests plus `archive.Tests.ps1`, `coordinator.Tests.ps1`, `enroll.Tests.ps1` and the unchanged legacy installer suite. Fixtures use ephemeral test keys, synthetic data and owned executables. Hosted Windows with Node 22 remains the acceptance environment; local Node 24 results alone do not certify a release.

## Legacy source-HEAD prototype preparation

The planned first product prototype is **codexs v1.0.0**. Track three independent versions: product `1.0.0`, native Codex CLI `0.162.1`, and upstream formatter `2.2.32`. Product identity comes from the formatter's canonical `CODEXS_VERSION` export through its `--codex --version` diagnostic; package.json, Cargo and lock versions remain upstream identities. A planned version is not an accepted release or a tested Git tag.

The installer invokes the supplied Node executable and formatter with `--codex --version` before staging. It requires exactly `codexs-statusline <semver>` and a successful exit, rejecting older formatters and malformed diagnostics. `launch.json` records the parsed `product_version` independently of native `version` and `source_sha`; the source SHA describes native artifact provenance, not the identity of uncommitted product changes.

Standalone `codexs --version` or `codexs -V` prints `codexs 1.0.0 (Codex CLI 0.162.1)` from that manifest without starting Codex. `codexs-statusline --version` or `-V` forwards to the formatter with `--codex` and prints `codexs-statusline 1.0.0`. These version-only commands need no settings file or interactive terminal. Normal launches still require settings and preserve forwarded arguments and exit codes.

The fork is0.162.1; official npm Codex may be newer. A0.165.0 official installation is not a matching helper source for this binary. The installer uses explicit, matching package inputs and never downgrades/replaces the official installation.

The footer is one line: Codex displays the first nonempty rendered output line. Extra imported lines remain saved, and the editor explains this limit. Preview values are synthetic examples; live statistics appear in Codex itself. The Codex copy initially uses `full` width, rather than reserving40 extra columns; later width choices are respected.

The editor inventories92 widget/layout entries:69 are available when their native or local inputs exist, and23 remain unavailable. It explains and blocks unavailable entries while retaining imported settings. The nine Task10 mappings are implemented: cached/total tokens, cache-hit rate/cache reads, input/output/total speed, session name and compaction count. Cache ratios use the selected current-prompt or session scope. Speeds use matching launch-local token deltas and active-turn wall time; windowed speed samples and compaction trigger/reclaimed details are unavailable. Missing native context capacity stays unknown. Claude account/status/cost and unsupported options are not replaced with invented Codex values. Existing configured local commands run only as the user has configured them; the editor preview does not execute them.

## Verify the preparation without installing

From the Codex checkout root, Windows PowerShell5.1:

```powershell
& ([scriptblock]::Create([IO.File]::ReadAllText((Join-Path (Get-Location) 'codexs/install.Tests.ps1'))))
```

These built-in assertions use owned temporary directories and synthetic package/version/disk/process probes. One small C# console probe checks actual shim argument/environment/exit behavior; it is not Codex and performs no network/authentication work. No Rust/Cargo compilation or actual Codex execution occurs. No Pester installation or execution-policy change is needed. Tests finish with native exit status0 only after their assertions pass, including expected nonzero child exits.

## Inputs required before a real installation

Do not run the real installer until the existing preview has passed the remaining Task7 manual checks, the candidate checks have passed, and the user has approved the exact installation/config/shim/PATH changes.

Prepare these explicit inputs:

- `SourceRoot`: the pinned Codex checkout. Its HEAD must match the reviewed CI source SHA, with no tracked changes under `codex-rs`. A later source revision requires matching hosted evidence/binary; the installer does not fetch, switch or rebuild it.
- `BinaryPath`: the release `codex.exe` downloaded from that exact successful hosted run. No local Rust build is required.
- `MainPackageRoot`: a pre-extracted `@openai/codex`0.162.1 package root containing its package.json.
- `HelperPackageRoot`: its declared optional Windows x64 platform package root. Its version must be0.162.1-win32-x64; the npm registry package is `@openai/codex@0.162.1-win32-x64`. Keep its whole vendor tree, including `bin`, `codex-path` and `codex-resources`.
- `NodePath`: an explicit `node.exe`; `FormatterPath`: the tested local ccstatusline `dist/ccstatusline.js`; `SettingsPath`: the separate Codex JSON file. The normal launcher requires these files to remain available.
- `EvidencePath`: a reviewed local JSON record with the actual hosted run references/results and downloaded binary SHA256. This is an input record, not a signed CI attestation; its provenance must be reviewed before installation. Do not generate success counts from guesses or edit evidence to bypass a failed run.

Matching npm packages can be downloaded into a controlled task directory with `npm.cmd pack --ignore-scripts`, then extracted after reviewing archive paths/integrity. That is a separate authorized network/preparation step, not a global install. Do not use the newer global package's helper files. The installer deliberately does not download packages or run npm scripts itself.

Evidence shape (all values below are placeholders to replace from verified CI):

```json
{
  "source_sha": "<full verified source SHA>",
  "version": "0.162.1",
  "target": "x86_64-pc-windows-msvc",
  "binary_sha256": "<SHA256 of the downloaded codex.exe>",
  "feature_run": "<successful feature run ID>",
  "acceptance_run": "<successful full/config/build run ID>",
  "feature": { "exit": 0, "passed": 144, "failed": 0 },
  "full": { "exit": 0, "passed": 5789, "failed": 0 },
  "config": { "exit": 0, "passed": 366, "failed": 0 },
  "build_exit": 0
}
```

The numbers shown describe the last verified0.162.1 source; replace them with the actual results for a different source, not minimum targets. Keep real payloads, session IDs, credentials, personal paths and user settings out of the repository. Optional captures are private local evidence only.

### Exact source policy and remaining gates

Read the selected source checkout's full revision with `git rev-parse HEAD`. The native artifact and successful feature/full/config/build evidence must name that exact revision, and the downloaded binary's independently verified SHA256 must match the evidence. Earlier accepted revisions and artifact names are historical evidence, not substitutes for the selected HEAD. Reconfirm those inputs before use; synthetic assertions do not authenticate hosted evidence.

The installer deliberately compares evidence `source_sha` to **HEAD**, after rejecting tracked native-source changes. Even a later installer-only commit changes HEAD and makes the existing artifact fail this check. Comparing only Cargo versions or accepting a matching `codex-rs` diff would weaken provenance: build dependencies and workflow/toolchain inputs can live outside that directory. This prototype introduces no such bypass or alternate revision flag.

To install from a later committed checkout under the existing policy, obtain a new hosted artifact and successful feature/full/config/build evidence at that exact HEAD, even if native files are unchanged. Reusing the older artifact is possible only with a separately supplied clean source checkout still pinned to its exact reviewed revision, with the same package, binary-hash and evidence checks; creating or switching that checkout requires the user's Git authorization. Installer/formatter identity remains separately reviewed. A future tree-based reuse policy would need an explicit complete build-input inventory and CI attestation, rather than a guessed list of native paths.

Outstanding real-install inputs/gates are concrete:

- Reviewed, extracted main package `@openai/codex@0.162.1` and its declared helper `@openai/codex@0.162.1-win32-x64`, including the entire Windows x64 vendor tree; verify package integrity and archive paths during separately approved preparation.
- Exact-source hosted release binary and reviewed feature/full/config/build evidence, run references and matching SHA256; no evidence counts may be inferred from these synthetic tests.
- Built and tested formatter diagnostic `codexs-statusline 1.0.0`, explicit Node/formatter paths, and reviewed separate Codex settings.
- Remaining manual application/editor acceptance, free-space/process/lock checks, and approval of the concrete installation/shim/config inputs. Review PATH separately if the shim directory is absent.
- After acceptance, a separately authorized product release/tag and future tracking record containing product version, native version, formatter version, native source SHA, binary SHA256 and hosted evidence references. Do not label an old SHA as the identity of uncommitted product code.

## Approved real installation, later

The full and baseline Windows suites now request one Rust test-harness thread per runner. This removes concurrent test-case execution around shared terminal/environment and real-shell fixtures; it is independent of Cargo build jobs. Feature, config, build and full CI jobs retain their parallel workflow scheduling. The observed full-suite readiness failure passed when rerun alone; this concurrency correction still needs a new full-suite result and does not identify the exact interacting test. All tests, readiness assertions, compiler settings and resource/time limits are retained. Sequential test execution can take longer.

Complete the remaining work in this order:

1. Publish the reviewed Windows workflow preparation with fresh Git permission, then obtain feature and full/config/build results for the same Codex SHA. A formatter-only push does not start native acceptance.
2. If the full suite reports the shell-readiness deadline, inspect `cargo.exit-readiness.log` in its validation-log artifact. The exact one-test diagnostic uses the already compiled target and runs inside the existing resource guard. It leaves the original full-suite failure and totals intact, even if isolation passes. A passing diagnostic alone is not full acceptance and does not prove why startup was delayed.
3. After native acceptance, review the exact-source binary, hash, evidence and matching pinned package inputs. Prepare downloads/extraction only after the separate preparation approval.
4. Complete the manual checks below with the existing preview before a real installation. Do not infer them from unit tests or a generally successful launch.
5. Review the stable separate Codex settings, installation/shims and any user PATH addition for explicit approval. Preserve the user's customized preview settings rather than resetting them from a generic example.
6. Verify both installed commands from a fresh terminal and unrelated directory. Multiline is a separate next task; an optional global formatter replacement or release/tag remains separately gated.

| Manual check | Required observation | State |
|---|---|---|
| Editor | Codex header/version and tab title; save/reopen retains widgets and extra lines | Pending observed acceptance |
| Live refresh | Complete a normal reply, then verify native context/tokens/limits as available; clock advances at the configured interval | Pending observed acceptance |
| Resize | Widen/narrow the terminal and observe safe refitting without broken glyphs/input | Pending observed acceptance |
| Failure fallback | A controlled failing/missing footer command selects the built-in footer and one warning for that session | Pending controlled fixture/manual run |
| Project trust | Prove a project config layer was loaded and verify its footer command execution marker remains absent | Pending controlled fixture/manual run |
| Lifecycle | Recorded exact child identities are absent after refresh/shutdown; idle soak leaves no owned descendants | Pending controlled fixture/manual run |
| Metrics | Cached/total values, session name, compactions and speeds follow actual native availability; speed is absent before a matching measurement | Pending observed acceptance |

The marker/PID fixtures must contain only synthetic data and stay in the approved private task directory. Do not copy credentials or capture real status payloads for these checks. A project directory whose config was never loaded is inconclusive. Record pass, fail or inconclusive for each case; existing saved Line2 is expected to remain absent from the current one-line footer.

After the separate real-install approval, load `install.ps1` as a scriptblock and pass `-Install` plus the eight input paths. For example, with `$inputs` already populated with the reviewed named inputs:

```powershell
$installer = Join-Path (Get-Location) 'codexs/install.ps1'
& ([scriptblock]::Create([IO.File]::ReadAllText($installer))) -Install @inputs
```

The standalone entry accepts no injectable test operations or alternative production destination. It installs under `%LOCALAPPDATA%\codexs`, and writes the two managed command shims under `%USERPROFILE%\.local\bin`. It does not edit `~/.codex/config.toml`, Claude settings, global npm packages, execution policy or PATH. The footer command is supplied through launch arguments, preserving the normal Codex config/authentication behavior without copying credentials.

Before writing, it validates source/package/helper versions, Windows x64 PE architecture, binary hash/version, nonzero successful hosted evidence, raw disk headroom of at least8GiB, required helper files, destination paths, running/locked files and shim ownership. It stages the complete vendor, replaces only staged `bin/codex.exe`, validates again, then renames old installation to a unique backup and stage to destination. These are sequential renames, not an atomic multi-directory transaction.

Copy/preflight failures leave the old installation. Later failures attempt to restore both old installation and old shims. Rollback failures name the retained backup for recovery. Existing backups are never deleted at start; failed new trees are retained for diagnosis. No user processes are forcibly terminated. Close active codexs processes before installing.

## Command discovery and everyday use

The final installation review must check whether `%USERPROFILE%\.local\bin` is already on the **user PATH**. If absent, adding that exact directory needs the user's separate approval. Do not add the source checkout or current directory to PATH. A user PATH entry makes both commands discoverable from any directory in newly opened terminals; an already running terminal keeps its previous PATH until refreshed.

After installation and any approved PATH update, open a fresh terminal:

```powershell
Get-Command codexs.cmd, codexs-statusline.cmd
codexs --version
codexs
```

In another terminal, `codexs-statusline` opens the editor. Save with Ctrl+S or Save & Exit. The next footer refresh reads the saved configuration. Changing settings in the editor must not alter your Claude configuration or trigger Claude/global install/update actions. Keep both original commands as fallbacks while manual checks are completed.

The editor requires an interactive terminal; piped stdin is rejected. Codex rendering also requires its separate config, so accidentally pointing it at Claude settings is rejected before migration or save. With PowerShell5.1 native quoting, use `'""'` for an empty argument, `'literal\"quote'` for a literal quote, and `-c "key='value with spaces'"` for a TOML string containing spaces. User `-c` arguments follow the launcher's default footer override and retain Codex's normal precedence; a deliberate later override can replace the footer command.

Validate from an unrelated directory too: starting directory, quoted/Unicode arguments, normal interactive input, shutdown/Ctrl+C, status updates, resize, fallback/warnings, loaded project-config rejection and exact child cleanup. Synthetic launcher tests do not replace these actual application checks.

## Legacy source-HEAD updates and rollback

The user handles Git operations. Select the desired upstream version in a separately scoped update, run hosted acceptance/build and obtain matching platform packages/evidence before rerunning this installer. Never mix a newer official package with an older fork.

For manual recovery after closing codexs, review the exact destination/backup/shim paths first. Preserve a failed tree by renaming it aside, restore the recorded backup to the destination, and restore the corresponding managed shims. Do not recursively delete a computed path or a previous backup to make room without checking the resolved path and obtaining approval. Retain known-good backups until a later installation has been verified in use.

## Managed signed updates (preparation)

The automatic-update controller and managed installer are being accepted separately from the legacy source-HEAD installer above. Production signing, first publication, recurring detection and enrollment still require their reviewed setup. Running the legacy installer does not enroll an existing prototype into automatic updates. Updating the official Codex package also does not replace the native binary in a managed codexs release.

After approved enrollment, the four managed `.cmd`/`.ps1` shims resolve one authenticated release containing the native CLI, matching helpers, formatter and updater. They preserve the caller's directory and use the stable editor settings file. Command discovery from any directory requires the approved shim directory on PATH; copying a source checkout onto PATH is unnecessary.

Normal `codexs` and `codexs-statusline` launches perform local verification first, adopt an already-ready compatible release, and start an eligible update check in the background. A check uses the fixed stable release feed, verifies the signed manifest and complete evidence, enforces disk/archive limits, and probes the extracted payload before marking it ready. It never builds Rust on the client. Offline or blocked checks preserve the current usable release and back off. An existing session retains its original release; adoption occurs on a later launch.

`codexs --version`, `codexs-statusline --version` and `codexs update-status` are local, read-only queries. They do not adopt a ready release. Status includes the current/previous/ready identities, schedule and bounded diagnostic information. A corrupt current payload can recover to the authenticated previous release before launch. A program that has already started and then fails is never automatically replayed. Use `codexs rollback` for explicit binary rollback after a runtime problem; it does not reverse arbitrary user-data migrations, and it does not restore or copy authentication/history files.

Task 11's `codexs/update/e2e.test.cjs` exercises enrollment, staging/adoption with a live old session, corrupt downloads, prelaunch recovery, explicit runtime rollback, offline/backoff, concurrent CLI/editor launches, clock rollback, low disk, worker death and commands without development tools or a source checkout. The default local mode compiles a tiny synthetic executable. It uses ephemeral signing keys and owned temporary roots, and injects only transport/disk observations into test children; production verification remains enabled. It does not run a real local Codex binary or install globally.

The read-only hosted bundle job repeats those cases using the accepted extracted native/helpers/formatter bytes and a test-signed envelope. Its mandatory recovery gate records the actual positive assertion count and refuses failed, cancelled, skipped, todo or empty results before issuing a bundle receipt. Test signatures are not production releases. Preserve the full gate output and exact source/artifact identities before requesting publication or enrollment.

For local development verification on Windows PowerShell 5.1, from the controller checkout with Node 22 or newer:

```powershell
$testFiles = @('upstream', 'release', 'update') | ForEach-Object {
    Get-ChildItem -LiteralPath (Join-Path 'codexs' $_) -Recurse -File -Filter '*.test.cjs'
} | Sort-Object FullName | ForEach-Object { $_.FullName }
& node codexs/release/check-tests.cjs @testFiles
if ($LASTEXITCODE -ne 0) { throw 'Node acceptance failed' }
```

Run the three updater PowerShell suites and legacy installer suite as well. Do not change execution policy to run them. Actual interactive editor/footer, trust, lifecycle and second-release adoption observations remain separate user acceptance gates.
