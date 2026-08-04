pub mod code;

pub struct Args {
    pub file_path: String,
}

pub fn parse_args() -> Result<Args, lexopt::Error> {
    use lexopt::prelude::*;

    let mut file_path = None;

    let mut parser = lexopt::Parser::from_env();
    while let Some(arg) = parser.next()? {
        match arg {
            Value(val) if file_path.is_none() => {
                file_path = Some(val.string()?);
            }
            Long("help") | Short('h') => {
                println!("Usage: zd <file_path>");
                std::process::exit(0);
            }
            _ => return Err(arg.unexpected()),
        }
    }

    Ok(Args {
        file_path: file_path.ok_or("missing argument FILE_PATH")?,
    })
}
