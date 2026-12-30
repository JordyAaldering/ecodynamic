use std::{
    io,
    num::NonZeroUsize,
    os::unix::net::UnixStream,
    process,
    sync::{LazyLock, Mutex, atomic},
};

use clap::Parser;
use ecodynamic_api::ClientMessage;
use ecodynamic_core::*;
use rapl_energy::Rapl;

use genetic::*;

static RAPL: LazyLock<Mutex<Rapl>> = LazyLock::new(|| {
    let rapl = Rapl::new(false).unwrap();
    log::trace!("Instantiated RAPL: {rapl:?}");
    Mutex::new(rapl)
});

/// Global system state, shared across all clients and threads.
static THREAD_UTILIZATION: atomic::AtomicU16 = atomic::AtomicU16::new(0);

// /// Global system state, shared across all clients and threads.
// static CURRENT_POWERCAP: atomic::AtomicU64 = atomic::AtomicU64::new(0);

#[derive(Clone, Parser)]
struct Args {
    /// Exit after handling a single client.
    #[arg(long, action)]
    once: bool,
    /// Idle power draw of the processor.
    #[arg(short('w'), long("idle"), default_value_t = 0.0)]
    idle_power: f32,
    /// Size of the letterbox/population for each task.
    #[arg(short('s'), long, default_value = "20")]
    letterbox_size: NonZeroUsize,
    /// Genetic controller configuration.
    #[command(flatten)]
    config: GeneticConfig,
    /// Hardware capabilities, defined in a .env file or environment variables.
    #[command(flatten)]
    env: HardwareCapabilities,
}

fn handle_client(
    stream: UnixStream,
    idle_power: f32,
    letterbox_size: NonZeroUsize,
    config: GeneticConfig,
    env: HardwareCapabilities,
) -> io::Result<()> {
    let mut client = socket::accept(stream)?;
    let app = *client.properties();

    let mut tasks = ApplicationContext::new(letterbox_size, |request| {
        GeneticController::new(
            letterbox_size.get(),
            &config,
            &app,
            &env,
            request.variants.clone(),
        )
    });

    let mut last_thread_count = 0;
    let result = (|| {
        while let Some(message) = client.read()? {
            match message {
                ClientMessage::Request(request) => {
                    let demand = tasks.request(&request);

                    let (index, controller) = tasks.current(&request)?;
                    controller
                        .store_state(index, THREAD_UTILIZATION.load(atomic::Ordering::Relaxed));

                    // Must be run after get_demand, because the controller tracks the number of threads in use
                    THREAD_UTILIZATION.fetch_add(demand.num_threads, atomic::Ordering::Relaxed);
                    last_thread_count = demand.num_threads;

                    set_powercap(demand.powercap_pct, env.max_power_uw)?;

                    client.write(&demand)?;
                }
                ClientMessage::Sample(mut sample) => {
                    THREAD_UTILIZATION.fetch_sub(last_thread_count, atomic::Ordering::Relaxed);
                    last_thread_count = 0;

                    // Subtract idle energy
                    sample.energy -= idle_power * sample.runtime;
                    sample.energy = sample.energy.max(f32::EPSILON);
                    tasks.push(sample)?;
                }
            }
        }
        Ok(())
    })();

    THREAD_UTILIZATION.fetch_sub(last_thread_count, atomic::Ordering::Relaxed);
    result
}

/// Set the power limit to the specified percentage of the maximum power limit.
fn set_powercap(powercap_pct: f32, max_power_uw: u64) -> io::Result<()> {
    let powercap = (powercap_pct * max_power_uw as f32).round() as u64;
    let mut rapl = RAPL.lock().unwrap();
    for package in &mut rapl.packages {
        for constraint in &mut package.constraints {
            constraint.set_power_limit_uw(powercap)?;
        }
    }
    Ok(())
}

/// Reset the power limits to their default values.
fn reset_power_limits() -> io::Result<()> {
    let mut rapl = RAPL.lock().unwrap();
    rapl.reset_power_limits(false)
}

fn main() -> io::Result<()> {
    dotenvy::dotenv().ok();

    env_logger::init();

    let Args {
        once,
        idle_power,
        letterbox_size,
        config,
        env,
    } = Args::parse();

    let listener = socket::open()?;

    // Ensure the socket is closed when a control-C occurs
    ctrlc::set_handler(|| {
        let _ = reset_power_limits();
        let _ = socket::close();
        process::exit(0);
    })
    .map_err(io::Error::other)?;

    let result = socket::serve(listener, once, move |stream| {
        handle_client(
            stream,
            idle_power,
            letterbox_size,
            config.clone(),
            env.clone(),
        )
    });
    let reset = reset_power_limits();
    let close = socket::close();
    result.and(reset).and(close)
}
