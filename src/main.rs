use axum_api::Cli;
use color_eyre::Report;

pub fn main() -> Result<(), Report>
{
    Cli::main()?;

    Ok(())
}
