# 007 - Version compatibility check - Eval

## Setup

Rust 1.100.0. `fake-engine` and a `fake-emu` test program print scripted
version output (format from LoHuWiKa#020 and emu#003). Check C13 needs
both real programs from their `dev`. `egui_kittest` as before.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test compat accepts` | supported 1.0: API 1.0 and 1.7 are `Compatible`; supported 0.1: API 0.1 is `Compatible`; protocol 0 to 0 with supported 0 to 0 is `Compatible` |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test compat rejects` | supported 1.0: API 2.0 and 0.9 are `Incompatible`; supported 0.1: API 0.2 and 1.0 are `Incompatible`, text contains `Studio supports engine API 0.1.`; exact `STU060` text with both versions. Protocol 1 to 1 with supported 0 to 0: exact `STU061` text |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test probe reads_versions` | fake output gives version and API as printed, extra fields ignored |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test probe timeout`, time limit 15 s | fake sleeps 30 s: state `Unknown` after 5 s, text contains `timed out after 5 s`, process killed |
| C5 | R3 | positive | `cargo test -p studio-core --release --locked --test probe checks_before_run` | probe called again before each run |
| C6 | R3 | negative | `cargo test -p studio-core --release --locked --test probe no_run_when_incompatible` | run request with `Incompatible` engine: no process started, exact `STU060` text |
| C7 | R4 | positive | `cargo test -p lohuwika-studio --release --locked --test gui incompat_dialog` (kittest), supported API set to 1.0 | dialog text starts `LoHuWiKa engine 2.0 is not compatible with this LoHuWiKa Studio. Studio supports engine API 1.x.`; badge visible; Details shows both versions |
| C8 | R4 | negative | same test | "Run" disabled while `Incompatible`; after the fake engine switches to 1.2 and "Check again": enabled |
| C9 | R5 | negative | `cargo test -p studio-core --release --locked --test compat not_found` | exact `STU062` texts for engine and emu; missing emu does not disable circuit runs |
| C10 | R6 | negative | `cargo test -p studio-core --release --locked --test probe unknown_output` | output `hello` and missing API field: state `Unknown`, text names program, exit code and raw first line, `STU063` |
| C11 | R7 | positive | `cargo test -p studio-core --release --locked --test about shows_real_versions` | `LoHuWiKa engine: 0.3 (API 1.0)` and emu line from fake probe |
| C12 | R7 | negative | `cargo test -p studio-core --release --locked --test about not_connected` | `NotFound`: exact `LoHuWiKa engine: not connected` (old expectation kept) |
| C13 | R2 | positive | `cargo test -p studio-core --release --locked --test probe needs_real_programs` with real `lohuwika` and `lohuwika-emu` | both `Compatible`, versions equal their own version output |
| C14 | R8 | negative | `cargo test -p studio-core --release --locked --test compat messages_are_sentences` | no message is a code only; every message ends with ` (STU06x)` |
| C15 | R4 | positive | manual: start with a fake engine 2.0, take a screenshot of the dialog; time limit 30 s | screenshot shows dialog text and badge |
| C16 | R5 | positive | `cargo test -p studio-core --release --locked --test compat found_no_error` | engine and emu found: no `STU062` text, state `Compatible` |
| C17 | R6 | positive | `cargo test -p studio-core --release --locked --test probe slow_but_valid` (fake answers after 3 s) | state `Compatible`, no `STU063` |
| C18 | R8 | positive | `cargo test -p studio-core --release --locked --test compat message_format`, supported API set to 1.0 | engine 2.0 text is exactly the R4 sentence followed by ` (STU060)` |

## Required tests

- `compat`, `probe`, `about`, `gui` and all fast tests.

## Done when

- All checks pass. `TEST_CHANGES.md` row exists. S0 acceptance "about box
  shows real engine and API version" is met; CI green on GitHub is still open.
