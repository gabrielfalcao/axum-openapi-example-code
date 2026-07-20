use clap::Parser;
use color_eyre::Report;
use iocore::Path;
use tomlfmt::prettify_file;

#[derive(Parser)]
#[command(version, about, long_about = "axum restful api")]
struct Cli {
    #[arg(required = true)]
    host: Ipv4Addr,

    #[arg(short, long)]
    port: u16,
}

fn main() -> Result<(), Report> {
    let args = Cli::parse();
    for path in args.paths.iter() {
        prettify_file(path, args.write_in_place)?;
    }
    Ok(())
}
