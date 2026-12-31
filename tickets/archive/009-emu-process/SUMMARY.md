# 009 - Summary

Done 2026-12-26, merged 2026-12-31. Version impact: Y. Last complete `PROGRESS.md`: commit `4ef27b41` on `ticket/009-emu-process`.

The work was finished on 2026-12-26 but never merged. On 2026-12-31 another session of the same person took the ticket over (stale lock, new
lock `3e41a56`), merged `dev` with 012, 041 and the cleanups, removed the left file `fake-engine.rs.orig` and ran everything again.

## Result

- `studio-core/src/cosim.rs`: case firmware setting in `studio-project.toml`
  (`[firmware."<case>"]`: `file`, `target`, optional `pins`), `list-targets`
  reader and `TargetList` (own thread), emu process (`serve --target <t>
  --firmware <file> --listen tcp:127.0.0.1:0`, waits for `listening on`
  without blocking, own process group, group kill on Unix), cosim file from
  the pin map with `address` and `target` of the run.
- `run.rs`: `Runner::set_firmware`, `Runner::events`; `CliRunner` phases
  start emu, run engine with `--cosim <result>.cosim.toml --events
  <result>.events.jsonl`, 2 s grace for the emu, then kill. New
  `RunEvent::Partial` (STU083, result kept). `RunControl` calls
  `CompatCheck::emu_connect` (studio#007) before each firmware run.
- Errors `STU080` to `STU087` ([docs/FIRMWARE.md](../../../docs/FIRMWARE.md)).
- `studio-app`: section "Firmware" below the run state, closed unless the
  case has firmware (checkbox, firmware
  file, target radio list from `list-targets`, pin map, Save); Run saves and
  passes the setting; state line `Partial: <result> (error STU083: ...)`;
  partial result opens in the waveform view.
- Waveform reader skips `# stopped at <t> s`. Pictures in `docs/img` redone.
- Fakes: `fake-emu list-targets` and `serve`; `fake-engine run --cosim`.

## Decisions

- 2026-12-26: setting in `studio-project.toml`, not a file in `cases/` (that
  would show as a case). Written with `toml_edit`; other keys stay.
- 2026-12-26: `--listen tcp:127.0.0.1:0`, port read from `listening on`.
  Same result as "Studio picks a free port", without a race between picking
  and binding.
- 2026-12-26: pin map = optional cosim TOML with one endpoint (LoHuWiKa
  example `cosim.toml` works as it is). R1 names only ELF and target, but
  `--cosim` needs pins. Without pin map: endpoint `u1` without pins.
- 2026-12-26: field "Firmware file", not "ELF": ESP32 targets take a flash
  image (`demo.bin`); the ELF is rejected by the emu (EMU018).
- 2026-12-26: E1028 (connection lost, protocol error) is also `Partial`: a
  crashing emu can give E1028 instead of E1023; LoHuWiKa keeps the CSV for
  E1022, E1023, E1028 alike.
- 2026-12-26: emu ending before `listening on` gives `STU082` at once with
  its first stderr line (for example EMU018), not after 5 s.
- 2026-12-26: Stop kills the engine; the emu sees the lost connection and
  ends; the 2 s grace and kill of R3 apply as at run end. Stopped and failed
  runs remove result, report, cosim and events files.
- 2026-12-26: `STU081` text `... this Studio needs 0.x.` (`<q>` = supported
  protocol range of studio#007, now `0`).
- 2026-12-26: C9 is `speed_medium`, not `speed_slow`: measured 5.2 s (both
  runs); a wrong class is test manipulation. C9 also compares with the CLI
  run byte for byte (CSV and events are deterministic, checked twice by
  hand); studio#011 does the product acceptance.
- 2026-12-26: firmware section is collapsible and closed unless the case has
  firmware. Reason: an always-open checkbox changed the checkbox count that
  the waveform tests of studio#008 assert; the run panel stays short.
- 2026-12-26: after studio#006 the firmware run also passes `--threads` of the
  core slider, and after studio#005 `--progress=json --progress-interval
  0.1` (progress lines feed the bar; a `Partial` run does not jump to 100 %).
  C9 passed again on the merged state.
- 2026-12-26: C9 lives in `tests/probe.rs` as
  `firmware_demo::speed_medium::needs_real_programs_esp32_demo`. Reason: the
  CI engine job of studio#032 runs all `#[ignore]` tests of `studio-core`
  except `needs_real_programs` and has no lohuwika-emu; the name keeps it out
  of that job and its count.
- 2026-12-26: emu version probe is synchronous like the engine probe of
  studio#007 (at most 5 s, milliseconds when healthy).

## Rejected approaches

- Studio picks the port by binding and closing a socket: race with other
  programs.
- Killing only the emu process: QEMU children stay when the emu hangs.

## Tests

| Command | Result (summary line) |
|---|---|
| `scripts/full-test.sh -j 4` (flock, studio#040) on 24861d1 | `full run: ok`; step 1: 42 binaries, 590 passed, 0 failed, 13 ignored; step 2 (`speed_slow` alone): 1 passed, 0 failed |
| `scripts/full-test.sh -j 5` on the final merge `4ef27b41` | 675 passed, 0 failed, 16 ignored |
| CI at `4ef27b41` (run 52961611326) | Linux, Windows, macOS, real engine, licences: success |
| 2026-12-31: C9 and `needs_real_programs` again, with LoHuWiKa `dev` 663f4e02 and lohuwika-emu `dev` f9d0743 | `ok. 2 passed; 0 failed` |
| `cargo test --release -p studio-core --test cosim` | `ok. 25 passed; 0 failed; 0 ignored` (5.2 s) |
| `cargo test --release -p lohuwika-studio --test gui firmware` (15 times) | `ok. 7 passed; 0 failed` each |
| `cargo test --release -p studio-core --test probe -- --ignored` (real programs, see docs/TESTING.md) | `ok. 2 passed; 0 failed` (C9 and `needs_real_programs`) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

Times (release, median of 3): fast tests of `cosim.rs` all under 1.2 s;
`speed_medium` 2.9 s, 3.2 s, 5.2 s, 5.2 s; C9 4.6 s to 23 s under load.

Eval C1 `targets_listed_exactly`, gui `firmware::target_list_shows_exactly_the_emu_targets`;
C2 `firmware_run_finishes_and_leaves_no_process`, `run_control_checks_emu_then_runs`;
C3 same (emu tick file stops; engine waited for); C4
`without_firmware_emu_not_started`, gui `run_without_firmware_setting`; C5
`emu_missing_stu080_nothing_started`; C6 `emu_protocol_99_stu081`; C7
`speed_medium::emu_never_listens_stu082_after_5_s` (5.2 s); C8
`emu_exits_at_half_partial_stu083` (0.6 s); C9
`firmware_demo::speed_medium::needs_real_programs_esp32_demo` (probe.rs,
LoHuWiKa `dev` abfa460c, lohuwika-emu `dev` b9d7d48); C10 `targets_fail_stu084`, gui
`target_list_error_stu084_and_empty`; C11 `without_firmware_emu_missing_runs`.
Also hang (E1022), linger after `bye` (2 s kill), Stop in both phases,
STU085, STU087, wave `# stopped at`. GUI never waits: `run_does_not_block`
passes; emu start and target list never block a frame.

## Test changes

None. One full run (10cc7e0) failed once in the new GUI test
`section_closed_without_firmware_open_with_it` (kittest step limit while the
target list loads); fixed in c3c2438 in this ticket's own new tests, which
now step instead of settling while loading. No existing test changed.

## Open points

- Not tried by hand in a window on 2026-12-31. The pictures in `docs/img` are of 2026-12-26, without the panel "Live edit" of 012.
- Windows: a hanging emu is killed alone; its children may stay (needs a job
  object). Linux and macOS kill the process group.
- No emu path setting; `LOHUWIKA_EMU_BIN` and `PATH` as in studio#007.
- C9 runs by hand (env); CI with the real emu is not set up (CI engine job of
  studio#032 has no lohuwika-emu). Candidate ticket.
