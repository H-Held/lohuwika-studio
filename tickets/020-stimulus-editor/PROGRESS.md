# 020 - Progress

Updated: 2026-12-26 UTC

## State

Stopped before any code. Blocked by LoHuWiKa: the project sidecar file has no
format for off-board devices, stimuli or sweeps yet.

Evidence (LoHuWiKa `dev`, 2026-12-26):

- `docs/TASKS.md` INT-09 "Project sidecar file": status `in progress`. "Open:
  devices, connector pins, device probes, `stimulus`, `limit_violations`."
- `docs/api/test.md`, "Not yet": "Sidecar devices, connector pins, device
  probes, `stimulus`, `limit_violations`: rest of INT-09."
- `library/SPEC.md` section 17: `[[instances]]` is only a "preview"; "The final
  form is defined with the engine (stage 3 and 4)."
- Keys the sidecar has today: `netlist`, `[report]`, `[simulation]`,
  `[[tests]]`, `[[comm_tolerance]]`. None for devices, stimuli, `.step` or
  tolerance runs.
- LoHuWiKa#012 defines stimuli only as the netlist directive
  `.stim <instance> <drive> <mode> <args>` (`docs/api/library.md`) and as
  `stim` in `[[tests]]` of a part file. LoHuWiKa#104 interference sources are
  source functions (`mains`, `eft`, `surge`, `esd`, `rfam`, `wifi`,
  `telegraph`) and subcircuits in `library/spice/interference.lib`, not `.stim`
  modes and not sidecar keys.

R1 (devices from the sidecar), R3 (sweep and Monte Carlo setup stored there)
and R4 (sidecar round trip) need sidecar keys that LoHuWiKa does not define.
AGENTS.md and the coordinator forbid a Studio format of its own.

## Next step

Coordinator decides. Options:

1. LoHuWiKa ticket for the rest of INT-09 (devices on connector pins,
   `stimulus`, sweep/tolerance setup in `<project>.lohuwika.toml`, validator
   codes, a check entry point without a run). Then 020 gets `Needs:` that
   ticket and status `blocked`.
2. Split: a new Studio ticket for a `.stim` line editor in the netlist (format
   of LoHuWiKa#012, exists), with preview plots; the sidecar part of 020 waits
   for option 1. This changes the ticket scope (R1, R4 say sidecar), so it is
   not done here without the coordinator.

## Decisions and assumptions

- 2026-12-26: stop instead of inventing sidecar keys. Reason: Studio must not
  define LoHuWiKa formats (AGENTS.md "Never duplicate engine or validator
  logic", coordinator order).

## Tests

None run. No code changed.

## Test changes

None.

## Open problems

- No validate-only entry point of `lohuwika` for `.stim` lines was found
  (only `lohuwika run`); relevant for option 2 (field errors without a run).
