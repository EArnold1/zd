use zd::{code, parse_args};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args()?;

    code::execute(std::path::Path::new(&args.file_path))?;

    Ok(())
}
