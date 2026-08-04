use zd::{ZdError, code, parse_args};

fn main() -> Result<(), ZdError> {
    let args = parse_args()?;

    code::execute(std::path::Path::new(&args.file_path))?;

    Ok(())
}
