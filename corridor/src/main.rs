mod controller;

use std::{io, num::NonZeroUsize, os::unix::net::UnixStream, process};

use clap::Parser;
use ecodynamic_api::ClientMessage;
use ecodynamic_core::*;

use crate::controller::CorridorController;

#[derive(Parser)]
struct Args {
    /// Exit after handling a single client.
    #[arg(long, action)]
    once: bool,
    /// Size of the letterbox for each task.
    #[arg(short('s'), long, default_value = "20")]
    letterbox_size: NonZeroUsize,
}

fn handle_client(stream: UnixStream, letterbox_size: NonZeroUsize) -> io::Result<()> {
    let mut client = socket::accept(stream)?;
    let max_threads = client.properties().max_threads;

    let mut tasks =
        ApplicationContext::new(letterbox_size, |_| CorridorController::new(max_threads));

    while let Some(message) = client.read()? {
        match message {
            ClientMessage::Request(request) => {
                let demand = tasks.request(&request);
                client.write(&demand)?;
            }
            ClientMessage::Sample(sample) => {
                tasks.push(sample)?;
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    env_logger::init();

    let Args {
        once,
        letterbox_size,
    } = Args::parse();

    let listener = socket::open()?;

    // Ensure the socket is closed when a control-C occurs
    ctrlc::set_handler(|| {
        let _ = socket::close();
        process::exit(0);
    })
    .map_err(io::Error::other)?;

    let result = socket::serve(listener, once, move |stream| {
        handle_client(stream, letterbox_size)
    });
    result.and(socket::close())
}
