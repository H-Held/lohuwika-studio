// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! State, actions, projects, version check and errors of LoHuWiKa Studio. No
//! GUI code.

mod about;
mod case_check;
mod case_doc;
mod compat;
mod cosim;
mod engine_messages;
mod error;
mod examples;
mod import;
mod kicad_sexpr;
mod library;
mod line_process;
mod live;
mod live_edit;
mod live_layout;
mod probe;
mod progress;
mod project;
mod project_tests;
mod recent;
mod report;
mod run;
mod run_report;
mod settings;
mod state;
mod stimuli;
mod threads;
mod version;
mod wave;
mod workspace;

pub use about::about_lines;
pub use case_check::{
    CHECK_COMMAND, CaseCheck, CaseChecker, CheckOutcome, CliCaseChecker, offers_check,
};
pub use case_doc::{
    CASE_EXTENSION, CASE_TEMPLATE, CaseDoc, NEW_CASE_STEM, UNDO_MAX, find, line_count, line_of,
    line_range, new_case,
};
pub use compat::{Compat, CompatCheck, CompatState, Program, ProtocolRange, Status};
pub use cosim::{
    CaseFirmware, DEFAULT_ENDPOINT, EMU_END_GRACE, EMU_START_TIMEOUT, EmuTarget, FIRMWARE_TABLE,
    LISTEN_ANY, LISTENING_PREFIX, PARTIAL_CODES, TARGETS_TIMEOUT, TargetList, cosim_path,
    cosim_toml, emu_program, events_path, firmware_stop_line, list_targets, parse_targets,
    read_case_firmware, serve_args, write_case_firmware,
};
pub use engine_messages::{LineMessage, line_messages, line_number};
pub use error::Error;
pub use examples::{
    EXAMPLE_CASE, EXAMPLES_FOLDER, Example, copy_example, example_firmware, find_examples,
    list_examples,
};
pub use import::{
    FileChooser, FileKind, IMPORT_LIMIT, IMPORT_NEEDS_PROJECT, ImportButton, ImportResult,
    Imported, KICAD_NOTE, classify, import_files,
};
pub use kicad_sexpr::{KicadInfo, KicadKind, read_kicad};
pub use library::{
    CHECK_DELAY, CategoryNode, CheckJob, CheckReport, CliChecker, Conflict, CurvePreview, CurveRef,
    Diagnostic, ImportPlan, ImportReport, LIBCHECK_PROGRAM, LIBCHECK_PROGRAM_OLD, LIBRARY_MANIFEST,
    LOHUWIKA_BIN_ENV, Library, LiveCheck, NEED_POINTS, ParamField, ParamKind, PartChecker, PartDoc,
    PartInfo, Resolution, apply_import, backup_path, category_tree, curve_preview,
    find_installed_library, find_libcheck, lohuwika_dirs, parse_libcheck_json, part_matches,
    place_diagnostics, plan_import, read_curve, scan_library, validate_part_id,
};
pub use live::{
    CONNECT_TIMEOUT, CliLiveEngine, DEFAULT_RUNS, LIVE_VERSION, LiveEnd, LiveEngine, LiveJob,
    LiveLine, LiveSession, LiveState, LiveStatus, LiveSummary, MAX_RUNS, McStats, MeasStats,
    NO_RUNS, Parsed, UPDATE_INTERVAL, UPDATES_PER_SECOND, WorstRun, max_per_second,
    parse_live_line, short_number, stats_line, worst_line,
};
pub use live_edit::{
    CliSessionLink, DEFAULT_SPEED, DEFAULT_STEP, EditParam, EditSession, EditSlider, EditStatus,
    MAX_VALUES, MIN_STEP, SPEEDS, SessionLink, edit_params,
};
pub use live_layout::{HIGHLIGHT_TIME, LayoutChange, LayoutCheck, LiveProblem};
pub use probe::{
    CliProber, EMU_ENV, EMU_PROGRAM, EmuInfo, Ended, EngineInfo, PROBE_TIMEOUT, Probe, Prober,
    Unknown, VERSION_ARGS, find_emu, parse_emu, parse_engine, probe_emu, probe_engine,
};
pub use progress::{
    EventKind, LINE_LIMIT, PROGRESS_ARGS, PROGRESS_OPTION, Patterns, Progress, ProgressEvent,
    RawLine, StderrLine, WAITING, classify_line, parse_line, read_lines,
};
pub use project::{PROJECT_FILE, PROJECT_FOLDERS, PROJECT_FORMAT, Project, validate_name};
pub use project_tests::{
    CliTestEngine, NO_TESTS, ProjectTest, TEST_REPORT_MAJOR, TESTS_FILE_SUFFIX,
    TESTS_FILE_SUFFIX_OLD, TestEnd, TestEngine, TestFailure, TestRequest, TestRow, TestSession,
    TestStatus, TestVerdict, error_line, last_line, parse_test_report, project_tests,
    project_threads, test_args, tests_file,
};
pub use recent::{RECENT_FILE, RECENT_MAX, Recent, RecentEntry, recent_file};
pub use report::{
    CliReportEngine, ExportState, ListState, REPORT_COMMAND, REPORT_PDF, RESULTS_SOURCE_PREFIX,
    RUN_FIRST, ReportCheck, ReportEnd, ReportEngine, ReportJob, ReportProblem, ReportSession,
    SELECT_ONE, Selection, WatchState, glob, group_by_source, lacks_report, latest_reports,
    matches_search, open_command, open_with_system, parse_check_list, problem_of, read_selection,
    report_args, report_file, save_selection, sync_sources, version_of,
};
pub use run::{
    CliRunner, ENGINE_ENV, ENGINE_ENV_OLD, ENGINE_PROGRAM, ENGINE_PROGRAM_OLD, EXIT_CHECKS_FAILED,
    RESULT_EXTENSION, RunControl, RunEvent, RunHandle, RunRequest, Runner, cases, engine_env,
    engine_env_with, find_engine, reserve_result, results, utc_stamp,
};
pub use run_report::{
    Measurement, REPORT_EXTENSION, REPORT_MAJOR, REPORT_TIME_MINOR, RunReport, Verdict,
    measure_times, parse_report, read_report, report_path, spice_number,
};
pub use settings::{SETTINGS_FILE, Settings, settings_file};
pub use state::{Action, State};
pub use stimuli::{
    CHECK_COPY_PREFIX, CHECK_PROJECT_COMMAND, CheckedText, CliProjectChecker, DEVICE_KEYS, Device,
    Mode, NO_PREVIEW_VALUE, OWNED_SECTIONS, PROJECT_CHECK_DELAY, PROJECT_CHECK_MAJOR, PartDrive,
    Preview, PreviewContext, Problem, ProjectCheck, ProjectChecker, ProjectDoc, RANDOM_NOTE,
    StimulusEditor, StimulusForm, Sweep, SweepKind, TolItem, TolTarget, Tolerance, UNKNOWN_KEY,
    check_project_args, parse_check_json, part_drives, preview, project_libraries,
    project_libraries_with, typed_value, value_text,
};
pub use threads::{
    CORES_LABEL, CoreChoice, CoreCount, NEXT_RUN_NOTE, SystemCores, THREADS_KEY, THREADS_OPTION,
    Threads,
};
pub use version::Version;
pub use wave::{
    DEFAULT_SHOWN, DigitalTrace, LoadedEvents, LoadedResult, NO_DATA, NO_NET, PinEvents, PinMap,
    PinRow, Signal, TimeView, UART_LINE_MAX, UartDirection, UartLine, UartSource, Waveform,
    format_value, nice_ticks, parse_events, parse_result, read_events, read_result, si_label,
    si_value, unit_of, with_unit, write_png,
};
pub use workspace::{
    COPY_EXAMPLE_TITLE, FolderDialog, IMPORT_RESULTS_MAX, NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE,
    Workspace,
};
