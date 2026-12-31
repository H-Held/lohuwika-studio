# Examples

studio#011. **Help → Examples** lists the examples shipped with LoHuWiKa: every
folder with a netlist (`*.cir`) in `examples/` next to the `lohuwika` program,
or up to two folders above it (`target/release` of a checkout). The program is
looked up as for a run: setting, `LOHUWIKA_BIN`, `PATH`. The list is read at the
start, on "Check again" and with new settings.

## Open an example

A click asks for a folder and makes a copy there as a new project, named like
the example (`esp32-demo`, then `esp32-demo 2`, ...). The original is only read.

- Netlists and their includes (`*.cir`, `*.inc`, `*.lib`) go into `cases/`,
  all other files keep their place. An example with a LoHuWiKa project file
  (`*.lohuwika.toml`) also keeps its netlists next to that file.
- A file that a netlist includes from outside the example, for example
  `../../library/spice/interference.lib`, goes into `libraries/`, and the copy of
  the netlist names it there.
- `circuit.cir` is selected: one click on **Run** starts it.

## ESP32-S3 demo

The copy also gets its firmware setting ([FIRMWARE.md](FIRMWARE.md)): target
`esp32s3`, pin map `cosim.toml` and the flash image
`examples/esp32s3/demo.bin` of the lohuwika-emu package (in a checkout below
`downloads/`). The ELF `esp32s3-demo.elf` next to it does not start: it is for
the debugger. When lohuwika-emu is installed later or moves, the next run finds
the image there.

After the run ([WAVEFORMS.md](WAVEFORMS.md#pins-and-uart)): the curve of the LED
net `gpio2`, the pins `GPIO2` and `GPIO4`, and in the UART console the boot
messages of the chip, `tick <n>` and `btn`.

## Errors

| Code | Text | When |
|---|---|---|
| `STU100` | `examples not found next to lohuwika (<path>)` | No folder with a netlist there; the menu entry is disabled |
| `STU101` | `example firmware <file> not found; install lohuwika-emu with examples` | On Run; the run does not start |
| `STU102` | `example <path> cannot be read: <reason>` | While copying; nothing is left of the copy |
| `STU014` | `cannot write '<path>': <reason>` | While copying; nothing is left of the copy |
