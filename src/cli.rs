use clap::Parser;
use color_eyre::Report;

use crate::server::server;
use crate::{Error, Result};
use iocore::Path;
use owo_colors::OwoColorize;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Parser)]
#[command(version, about, long_about = "axum restful api")]
pub struct Cli {
    #[arg(default_value = "127.0.0.1")]
    host: Ipv4Addr,

    #[arg(short, long, default_value = "3333")]
    port: u16,
}
impl Cli {
    pub fn bind_address(&self) -> SocketAddrV4 {
        SocketAddrV4::new(self.host, self.port)
    }

    pub fn main() -> Result<()> {
        let args = Cli::parse();
        let http_addr = format!("http://{host}:{port}", host = args.host, port = args.port)
            .truecolor(141, 204, 48)
            .to_string();
        let swagger_path = format!("/swagger-ui")
            .truecolor(240,  79, 120)
            .to_string();
        let banner = "listening on".truecolor(37, 166, 197).to_string();
        eprintln!("{banner} {http_addr}{swagger_path}",);
        let bind_addr = args.bind_address();
        let mut rt = tokio::runtime::Runtime::new()?;

        rt.block_on(async {
            server(bind_addr).await.expect("server tokio main");
        });

        Ok(())
    }
}
