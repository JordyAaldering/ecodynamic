mod controller;

use std::{io::{self, BufReader, Write}, os::unix::net::UnixStream, path::{Path, PathBuf}, process, thread};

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

fn handle_client(mut stream: UnixStream, out: &Path) -> io::Result<()> {
    let mut rdr = BufReader::new(stream.try_clone()?);

    // First message must be the application's capabilities
    let capabilities = socket::accept(&mut rdr)?;

    let mut tasks = ApplicationContext::new(
        1,
        |_| FixedController::new(capabilities.max_threads),
    );

    loop {
        match socket::read(&mut rdr)? {
            socket::Response::Request(request) => {
                let demand = tasks.request(&request);
                socket::write(&mut stream, &demand)?;
            }
            socket::Response::Sample(sample) => {
                log_to_file(&sample, out)?;
                tasks.push(sample);
            }
            socket::Response::Disconnect => {
                return Ok(());
            }
        }
    }
}

fn main() -> io::Result<()> {
    env_logger::init();

    let Args {
        once,
        out,
    } = Args::parse();

    let listener = socket::open()?;

    // Ensure the socket is closed when a control-C occurs
    ctrlc::set_handler(|| {
        let _ = socket::close();
        process::exit(0);
    }).unwrap();

    if once {
        let stream = listener.incoming().next().unwrap()?;
        handle_client(stream, &out)?;
    } else {
        for stream in listener.incoming().map_while(Result::ok) {
            let out = out.clone();
            thread::spawn(move || {
                handle_client(stream, &out).unwrap()
            });
        }
    }

    socket::close()
}
