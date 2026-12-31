// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Waveform viewer logic (studio#008): result CSV reader, min/max decimation,
//! time view with zoom and cursors, number formats, PNG writer. No GUI code.

mod events;
mod format;
mod minmax;
mod png;
mod result;
mod view;

pub use events::{
    DigitalTrace, LoadedEvents, NO_NET, PinEvents, PinMap, PinRow, UART_LINE_MAX, UartDirection,
    UartLine, UartSource, parse_events, read_events,
};
pub use format::{format_value, nice_ticks, si_label, si_value, with_unit};
pub use png::write_png;
pub use result::{
    DEFAULT_SHOWN, LoadedResult, NO_DATA, Signal, Waveform, parse_result, read_result, unit_of,
};
pub use view::TimeView;
