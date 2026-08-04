use crate::error::ZdError;

pub mod code;

pub struct Args {
    pub file_path: String,
}

pub fn parse_args() -> Result<Args, ZdError> {
    use lexopt::prelude::*;

    let mut file_path = None;

    let mut parser = lexopt::Parser::from_env();
    while let Some(arg) = parser
        .next()
        .map_err(|err| ZdError::ParseArgs(err.to_string()))?
    {
        match arg {
            Value(val) if file_path.is_none() => {
                file_path = Some(
                    val.string()
                        .map_err(|err| ZdError::ParseArgs(err.to_string()))?,
                );
            }
            Long("help") | Short('h') => {
                println!("Usage: zd <file_path>");
                std::process::exit(0);
            }
            _ => {
                let err = arg.unexpected();
                return Err(ZdError::ParseArgs(err.to_string()));
            }
        }
    }

    Ok(Args {
        file_path: file_path.ok_or_else(|| ZdError::MissingArgument("FILE_PATH".into()))?,
    })
}
