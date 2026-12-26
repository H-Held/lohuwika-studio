// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! CPU core setting of a project (studio#006). Studio only stores the value
//! and passes `lohuwika run --threads <n|auto>`; the engine decides how many
//! threads it really uses (LoHuWiKa#008). Studio does no thread work itself.

use std::fmt;
use std::num::{NonZeroU32, NonZeroUsize};

use crate::Error;

/// Key in `studio-project.toml`. Missing means [`Threads::Auto`].
pub const THREADS_KEY: &str = "threads";

/// Label of the core slider in the run panel.
pub const CORES_LABEL: &str = "CPU cores";

/// Shown next to the slider while a run is going.
pub const NEXT_RUN_NOTE: &str = "A change applies to the next run.";

/// Engine option for the core setting.
pub const THREADS_OPTION: &str = "--threads";

/// Number of threads for the engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Threads {
    /// The engine chooses.
    #[default]
    Auto,
    /// At most this many threads.
    Count(NonZeroU32),
}

impl Threads {
    /// Value of `threads` in the project file; `None`: key missing.
    /// Allowed: `"auto"` or a whole number from 1. Other values: `STU051`.
    pub fn from_value(value: Option<&toml::Value>) -> Result<Self, Error> {
        let Some(value) = value else {
            return Ok(Self::Auto);
        };
        match value {
            toml::Value::String(text) if text == "auto" => Ok(Self::Auto),
            toml::Value::Integer(n) => u32::try_from(*n)
                .ok()
                .and_then(NonZeroU32::new)
                .map(Self::Count)
                .ok_or_else(|| invalid(value)),
            _ => Err(invalid(value)),
        }
    }

    /// Thread count, `None` for `Auto`.
    pub const fn count(self) -> Option<u32> {
        match self {
            Self::Auto => None,
            Self::Count(n) => Some(n.get()),
        }
    }
}

impl fmt::Display for Threads {
    /// `auto` or the number, as passed to `--threads`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Count(n) => write!(f, "{n}"),
        }
    }
}

fn invalid(value: &toml::Value) -> Error {
    let value = match value {
        toml::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Error::InvalidThreads { value }
}

/// Logical cores of this machine. The GUI uses [`SystemCores`], tests a fixed
/// number.
pub trait CoreCount {
    /// `None`: the number is not known.
    fn cores(&self) -> Option<NonZeroUsize>;
}

/// Cores from `std::thread::available_parallelism()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemCores;

impl CoreCount for SystemCores {
    fn cores(&self) -> Option<NonZeroUsize> {
        std::thread::available_parallelism().ok()
    }
}

/// What the core slider shows for a saved value on this machine.
///
/// Slider positions: `0` is Auto, `1` to [`Self::max`] are thread counts. The
/// thread count 0 has no position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreChoice {
    saved: Threads,
    cores: Option<u32>,
}

impl CoreChoice {
    pub fn new(saved: Threads, cores: Option<NonZeroUsize>) -> Self {
        let cores = cores.map(|n| u32::try_from(n.get()).unwrap_or(u32::MAX));
        Self { saved, cores }
    }

    /// Highest slider position: the cores here, `1` if they are not known.
    pub fn max(&self) -> u32 {
        self.cores.unwrap_or(1)
    }

    /// Value used for runs: the saved value, at most [`Self::max`].
    pub fn effective(&self) -> Threads {
        match self.saved {
            Threads::Count(n) if n.get() > self.max() => {
                NonZeroU32::new(self.max()).map_or(Threads::Auto, Threads::Count)
            }
            other => other,
        }
    }

    /// Slider position of [`Self::effective`].
    pub fn position(&self) -> u32 {
        self.effective().count().unwrap_or(0)
    }

    /// Value of a slider position; positions above [`Self::max`] give the max.
    pub fn at(&self, position: u32) -> Threads {
        NonZeroU32::new(position.min(self.max())).map_or(Threads::Auto, Threads::Count)
    }

    /// Text for a slider position: `Auto` or the number.
    pub fn position_text(position: u32) -> String {
        if position == 0 {
            "Auto".to_string()
        } else {
            position.to_string()
        }
    }

    /// `Auto (8 cores available)`, `3 (8 cores available)`; cores not known:
    /// `Auto (number of cores unknown)`.
    pub fn label(&self) -> String {
        let value = Self::position_text(self.position());
        match self.cores {
            Some(1) => format!("{value} (1 core available)"),
            Some(n) => format!("{value} ({n} cores available)"),
            None => format!("{value} (number of cores unknown)"),
        }
    }

    /// Text when the saved value is above the cores here (R4).
    pub fn warning(&self) -> Option<String> {
        let saved = self.saved.count()?;
        let max = self.max();
        (saved > max).then(|| {
            let cores = if max == 1 { "core" } else { "cores" };
            format!("Saved value {saved} is higher than the {max} {cores} here, using {max}.")
        })
    }
}

/// `lohuwika run` rejected `--threads` as unknown option (exit code 2): an
/// engine before LoHuWiKa#008.
pub(crate) fn threads_unsupported(code: Option<i32>, stderr: &str) -> bool {
    code == Some(2)
        && stderr
            .lines()
            .any(|line| line.contains("unknown option") && line.contains(THREADS_OPTION))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_only_for_threads_option() {
        let text = "lohuwika: error: unknown option '--threads'\nRun 'lohuwika --help' for usage.";
        assert!(threads_unsupported(Some(2), text));
        assert!(!threads_unsupported(Some(1), text));
        assert!(!threads_unsupported(
            Some(2),
            "lohuwika: error: unknown option '--bogus'"
        ));
        assert!(!threads_unsupported(
            Some(2),
            "lohuwika: error: option --threads needs a positive integer or 'auto'"
        ));
    }
}
