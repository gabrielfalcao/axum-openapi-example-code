use axum_api::Cli;
use color_eyre::Report;

pub fn main() -> Result<(), Report> {
    let application = Cli::parser();
    application.main()?;

    Ok(())
}
