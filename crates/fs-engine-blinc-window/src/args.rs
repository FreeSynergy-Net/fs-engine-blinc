//! The command line of the window binary, as the starter spawns it: `--program <name> --frontend <name>`. The runtime folder is NOT an
//! argument: the window reads `XDG_RUNTIME_DIR` (the one variable the starter sets besides the display, A1 row 15112).
//!
//! Pattern: Value Object – the two arguments parsed once; the exit codes the starter reads are named here.

use std::path::PathBuf;

/// The window ended as the person wanted (closed, or detached).
pub const EXIT_OK: i32 = 0;
/// The command line is not the one the starter sends.
pub const EXIT_USAGE: i32 = 2;
/// The contract of the program host is not the one this window speaks.
pub const EXIT_CONTRACT: i32 = 7;

/// The two arguments of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The program the window shows.
    pub program: String,
    /// The frontend of that program.
    pub frontend: String,
}

impl Args {
    /// Parse the arguments after the program name.
    ///
    /// # Errors
    /// A text naming the fault, for an unknown flag (`--runtime` too), a missing value, a repeated flag or a missing one of the two.
    pub fn parse<I: IntoIterator<Item = String>>(arguments: I) -> Result<Self, String> {
        let (mut program, mut frontend) = (None, None);
        let mut arguments = arguments.into_iter();
        while let Some(flag) = arguments.next() {
            let slot = match flag.as_str() {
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
        match (program, frontend) {
            (Some(program), Some(frontend)) => Ok(Self { program, frontend }),
            _ => Err("--program and --frontend are both needed".to_string()),
        }
    }
}

/// The runtime folder of the process: the value of `XDG_RUNTIME_DIR`, which must be an absolute path.
///
/// # Errors
/// A text when the variable is missing or the path is not absolute.
pub fn runtime_folder(value: Option<std::ffi::OsString>) -> Result<PathBuf, String> {
    let folder = PathBuf::from(value.ok_or("XDG_RUNTIME_DIR is not set")?);
    if folder.is_absolute() {
        Ok(folder)
    } else {
        Err("XDG_RUNTIME_DIR is not an absolute path".to_string())
    }
}

/// What the window starts from: its two arguments and the folder of the runtime sockets, each judged once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    /// The arguments of the starter.
    pub args: Args,
    /// The runtime folder (`XDG_RUNTIME_DIR`), absolute.
    pub runtime: PathBuf,
}

impl Start {
    /// Judge the command line and the environment together; the one place the binary reads them.
    ///
    /// # Errors
    /// The refusal text and the exit code the starter reads ([`EXIT_USAGE`]): no window is opened for a start that is not the starter's.
    pub fn read<I: IntoIterator<Item = String>>(
        arguments: I,
        runtime: Option<std::ffi::OsString>,
    ) -> Result<Self, (i32, String)> {
        let args = Args::parse(arguments).map_err(|why| (EXIT_USAGE, why))?;
        let runtime = runtime_folder(runtime).map_err(|why| (EXIT_USAGE, why))?;
        Ok(Self { args, runtime })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn the_two_arguments_in_any_order_are_read() {
        let args = Args::parse(words("--program people --frontend manager")).unwrap();
        assert_eq!(
            (args.program.as_str(), args.frontend.as_str()),
            ("people", "manager")
        );
        assert!(Args::parse(words("--frontend manager --program people")).is_ok());
    }

    #[test]
    fn a_missing_repeated_unknown_runtime_or_valueless_argument_is_refused() {
        for line in [
            "--program people",
            "--program a --program b --frontend f",
            "--program a --frontend f --extra",
            "--program a --frontend f --runtime /run/x",
            "--program a --frontend",
            "--program --frontend f",
        ] {
            assert!(Args::parse(words(line)).is_err(), "{line}");
        }
    }

    #[test]
    fn the_runtime_folder_is_the_absolute_xdg_runtime_dir() {
        // The temp folder is absolute on every platform (a Unix path with a leading slash is not absolute on Windows).
        let absolute = std::env::temp_dir();
        assert_eq!(
            runtime_folder(Some(absolute.clone().into_os_string())),
            Ok(absolute)
        );
        assert!(runtime_folder(None).is_err());
        assert!(runtime_folder(Some("run/user".into())).is_err());
    }

    #[test]
    fn the_start_needs_arguments_and_an_absolute_runtime_folder() {
        let absolute = std::env::temp_dir();
        let start = Start::read(
            words("--program people --frontend manager"),
            Some(absolute.clone().into_os_string()),
        )
        .unwrap();
        assert_eq!(
            (start.args.program.as_str(), start.runtime),
            ("people", absolute.clone())
        );
        let usage = |line: &str, runtime: Option<std::ffi::OsString>| {
            Start::read(words(line), runtime).unwrap_err().0
        };
        assert_eq!(
            usage("--program people", Some(absolute.into_os_string())),
            EXIT_USAGE
        );
        assert_eq!(
            usage("--program people --frontend manager", None),
            EXIT_USAGE
        );
    }
}
