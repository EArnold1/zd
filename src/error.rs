use std::fmt;

#[derive(Debug)]
pub enum ZdError {
    MissingArgument(String),
    InvalidPath(String),
    LaunchFailed { command: String, details: String },
    Io(std::io::Error),
    ParseArgs(String),
}

impl fmt::Display for ZdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingArgument(arg) => write!(f, "missing argument {arg}"),
            Self::InvalidPath(path) => write!(f, "invalid path: {path}"),
            Self::LaunchFailed { command, details } => {
                write!(f, "failed to launch {command}: {details}")
            }
            Self::Io(err) => write!(f, "{err}"),
            Self::ParseArgs(details) => write!(f, "{details}"),
        }
    }
}

impl std::error::Error for ZdError {}

impl From<std::io::Error> for ZdError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
