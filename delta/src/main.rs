mod controller;

use std::{io, num::NonZeroUsize, os::unix::net::UnixStream, process};

use clap::Parser;
use ecodynamic_api::ClientMessage;
use ecodynamic_core::*;

use crate::controller::DeltaController;

#[derive(Clone, Parser)]
struct Args {
    /// Exit after handling a single client.
    #[arg(long, action)]
    once: bool,
    /// Idle power draw of the processor.
    #[arg(short('w'), long("idle"), default_value_t = 0.0)]
    idle_power: f32,
    /// Size of the letterbox for each task.
    #[arg(short('s'), long, default_value = "20")]
    letterbox_size: NonZeroUsize,
}

fn handle_client(
    stream: UnixStream,
    idle_power: f32,
    letterbox_size: NonZeroUsize,
) -> io::Result<()> {
    let mut client = socket::accept(stream)?;
    let max_threads = client.properties().max_threads;

    let mut tasks = ApplicationContext::new(letterbox_size, |_| DeltaController::new(max_threads));

    while let Some(message) = client.read()? {
        match message {
            ClientMessage::Request(request) => {
                let demand = tasks.request(&request);
                client.write(&demand)?;
            }
            ClientMessage::Sample(mut sample) => {
                // Subtract idle energy
                sample.energy -= idle_power * sample.runtime;
                sample.energy = sample.energy.max(f32::EPSILON);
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
        idle_power,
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
        handle_client(stream, idle_power, letterbox_size)
    });
    result.and(socket::close())
}
