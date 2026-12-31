# Firmware co-simulation

studio#009. A case can run with real firmware: Studio starts lohuwika-emu and
LoHuWiKa together (LoHuWiKa `docs/api/cosim.md`, LoHuWiKa#057). Studio holds
no protocol logic.

## Case setting

Select a case, open the section "Firmware" below the run state (open by
default when the case has firmware), tick "Run with firmware (lohuwika-emu)",
fill in:

| Field | Meaning |
|---|---|
| Firmware file | Path relative to the project (or absolute): what the target takes for `--firmware` (ELF, Intel HEX, or for ESP32 the flash image `demo.bin`) |
| Target | One row of `lohuwika-emu list-targets`, read when the section opens and on "Reload targets". Studio has no target list of its own |
| Pin map | Optional cosim TOML with exactly one `[[endpoint]]` and its `[[endpoint.pin]]` tables (format: LoHuWiKa `docs/api/cosim.md`), for example LoHuWiKa `examples/esp32-demo/cosim.toml`. Without it the endpoint `u1` has no pins |

"Save firmware setting" (and Run) writes it into `studio-project.toml`:

```toml
[firmware."board.cir"]
file = "firmware/demo.bin"
target = "esp32s3"
pins = "cases/board.cosim.toml"
```

No entry: the case runs as before, lohuwika-emu is not started.

Ready to run: Help → Examples → "ESP32-S3 demo" ([EXAMPLES.md](EXAMPLES.md)).

## Run

1. Version check of lohuwika-emu (studio#007), then
   `lohuwika-emu serve --target <t> --firmware <file> --listen tcp:127.0.0.1:0`.
   lohuwika-emu picks a free port and prints `listening on tcp:127.0.0.1:<port>`.
2. Studio waits for this line up to 5 s without blocking the window.
3. `results/<case>-<UTC time>.cosim.toml`: the pin map with `address` and
   `target` of this run.
4. `lohuwika run -o <result> --report json <report> --cosim <cosim file>
   --events results/<case>-<UTC time>.events.jsonl <case>`.
5. Run end or Stop: LoHuWiKa sends `bye`, lohuwika-emu ends. What is left
   after 2 s is killed, on Linux and macOS with its process group (QEMU and
   other emulator children).

lohuwika-emu is found through `LOHUWIKA_EMU_BIN`, then `PATH`. It must find
its emulators itself: package layout (`emulators/` next to the program).

The waveform panel shows the pins and the UART of the run:
[WAVEFORMS.md](WAVEFORMS.md#pins-and-uart) (studio#010).

## Errors

| Code | Text | When |
|---|---|---|
| `STU080` | `lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works.` | Firmware case, no lohuwika-emu. Run not started |
| `STU081` | `lohuwika-emu <version> uses protocol <p>; this Studio needs <q>.x.` | No common protocol (studio#007). Run not started |
| `STU082` | `lohuwika-emu did not start within 5 s: <first stderr line>` | No `listening on` within 5 s, or lohuwika-emu ended before. lohuwika-emu killed |
| `STU083` | `firmware simulation stopped: <LoHuWiKa error line>` | LoHuWiKa ended with E1022, E1023 or E1028. State `Partial`: the result up to the stop is kept (last line `# stopped at <t> s`) |
| `STU084` | `cannot read targets: <first stderr line>` | `list-targets` failed; target list empty |
| `STU085` | `invalid firmware setting of case '<case>' in studio-project.toml: <reason>` | Entry wrong or incomplete |
| `STU086` | `cannot start lohuwika-emu '<path>': <reason>` | Program exists but does not start |
| `STU087` | `cannot read pin map '<path>': <reason>` | Pin map missing, no TOML, or not exactly one `[[endpoint]]` |

Other LoHuWiKa errors of a firmware run (E1020, E1024 to E1027, E1029) stay
`STU031`; no result is kept.

## Limits

- One endpoint per case.
- Windows: Studio kills lohuwika-emu itself only; children it started may
  stay when it hangs.
- Pin and UART view: studio#010.
