#![forbid(unsafe_code)]

use anyhow::Error;
use structopt::StructOpt;

fn main() -> Result<(), Error> {
    let cfg = witx_codegen::Config::from_args();

    witx_codegen::generate(&cfg)?;

    Ok(())
}
