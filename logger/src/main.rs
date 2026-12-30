mod controller;

use std::{
    io::{self, Write},
    num::NonZeroUsize,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process,
};

use clap::Parser;
use ecodynamic_api::*;
use ecodynamic_core::*;

use crate::controller::FixedController;

#[derive(Parser)]
struct Args {
    /// Exit after handling a single client.
    #[arg(long, action)]
    once: bool,
    /// Path to the output file.
    #[arg(short('o'), long)]
    out: PathBuf,
}

fn log_to_file(sample: &Sample, path: &Path) -> io::Result<()> {
    let Sample {
        task_id,
        energy,
        runtime,
        usertime,
    } = sample;

    let csv = format!(
        "{},{},{},{}\n",
        task_id,
        energy,
        runtime,
        usertime.unwrap_or_default()
    );

    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(csv.as_bytes())
}

fn handle_client(stream: UnixStream, out: &Path) -> io::Result<()> {
    let mut client = socket::accept(stream)?;
    let max_threads = client.properties().max_threads;

    let mut tasks =
        ApplicationContext::new(NonZeroUsize::MIN, |_| FixedController::new(max_threads));

    while let Some(message) = client.read()? {
        match message {
            ClientMessage::Request(request) => {
                let demand = tasks.request(&request);
                client.write(&demand)?;
            }
            ClientMessage::Sample(sample) => {
                log_to_file(&sample, out)?;
                tasks.push(sample)?;
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    env_logger::init();

    let Args { once, out } = Args::parse();

    let listener = socket::open()?;

    // Ensure the socket is closed when a control-C occurs
    ctrlc::set_handler(|| {
        let _ = socket::close();
        process::exit(0);
    })
    .map_err(io::Error::other)?;

    let result = socket::serve(listener, once, move |stream| handle_client(stream, &out));
    result.and(socket::close())
}
