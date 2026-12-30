//! The command line of the window binary, as the starter spawns it: `--runtime <dir> --program <name> --frontend <name>`.
//!
//! Pattern: Value Object – the three arguments parsed once; the exit codes the starter reads are named here.

use std::path::PathBuf;

/// The window ended as the person wanted (closed, or detached).
pub const EXIT_OK: i32 = 0;
/// The command line is not the one the starter sends.
pub const EXIT_USAGE: i32 = 2;
/// The contract of the program host is not the one this window speaks.
pub const EXIT_CONTRACT: i32 = 7;

/// The three arguments of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The runtime folder (the same value as `XDG_RUNTIME_DIR` of the process).
    pub runtime: PathBuf,
    /// The program the window shows.
    pub program: String,
    /// The frontend of that program.
    pub frontend: String,
}

impl Args {
    /// Parse the arguments after the program name.
    ///
    /// # Errors
    /// A text naming the fault, for an unknown flag, a missing value, a repeated flag or a missing one of the three.
    pub fn parse<I: IntoIterator<Item = String>>(arguments: I) -> Result<Self, String> {
        let (mut runtime, mut program, mut frontend) = (None, None, None);
        let mut arguments = arguments.into_iter();
        while let Some(flag) = arguments.next() {
            let slot = match flag.as_str() {
                "--runtime" => &mut runtime,
                "--program" => &mut program,
                "--frontend" => &mut frontend,
                other => return Err(format!("unknown argument {other}")),
            };
            let value = arguments
                .next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| format!("{flag} needs a value"))?;
            if slot.replace(value).is_some() {
                return Err(format!("{flag} given twice"));
            }
        }
        match (runtime, program, frontend) {
            (Some(runtime), Some(program), Some(frontend)) => Ok(Self {
                runtime: PathBuf::from(runtime),
                program,
                frontend,
            }),
            _ => Err("--runtime, --program and --frontend are all needed".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn the_three_arguments_in_any_order_are_read() {
        let args = Args::parse(words(
            "--program people --runtime /run/x --frontend manager",
        ))
        .unwrap();
        assert_eq!(args.runtime, PathBuf::from("/run/x"));
        assert_eq!(
            (args.program.as_str(), args.frontend.as_str()),
            ("people", "manager")
        );
    }

    #[test]
    fn a_missing_repeated_unknown_or_valueless_argument_is_refused() {
        for line in [
            "--program people --runtime /run/x",
            "--program a --program b --runtime /r --frontend f",
            "--program a --runtime /r --frontend f --extra",
            "--program a --runtime /r --frontend",
            "--program --runtime /r --frontend f",
        ] {
            assert!(Args::parse(words(line)).is_err(), "{line}");
        }
    }
}
