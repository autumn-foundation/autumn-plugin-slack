//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The file that the `verus` task checks.
pub const VERUS_SPECS: &[&str] = &["verus/policy.rs"];

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run each test: unit, integration and doc tests.",
        steps: &[Step::Cargo(&["test", "--locked"])],
    },
    Task {
        name: "coverage",
        about: "Run the tests with coverage. Fail under 85% of the lines. Writes lcov.info.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--all-targets",
            "--fail-under-lines",
            "85",
            "--lcov",
            "--output-path",
            "lcov.info",
        ])],
    },
    Task {
        name: "doctest",
        about: "Run the README and API doc examples. Coverage does not run them.",
        steps: &[Step::Cargo(&["test", "--locked", "--doc"])],
    },
    Task {
        name: "verus",
        about: "Build Verus at the pinned commit and verify the policy spec.",
        steps: &[Step::Run("verus", crate::verus::run)],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "coverage",
    "doctest",
    "verus",
];

/// The tasks that only run locally.
pub const LOCAL: &[&str] = &["test", "pre-commit"];
