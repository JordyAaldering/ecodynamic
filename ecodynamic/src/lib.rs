mod connection;

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io,
    time::Instant,
};

use ecodynamic_api::*;
use rapl_energy::Rapl;

pub use crate::connection::Connection;

pub fn connect(max_threads: u16) -> io::Result<Connection> {
    Connection::connect(max_threads)
}

pub fn task<'a>(connection: &'a mut Connection, label: &str) -> Task<'a> {
    Task::new(connection, label)
}

pub struct Task<'a> {
    connection: &'a mut Connection,
    task: i32,
    variants: Vec<i32>,
    start: Option<(Instant, Rapl)>,
}

impl<'a> Task<'a> {
    pub fn new(connection: &'a mut Connection, label: &str) -> Self {
        Self {
            connection,
            task: hash_label(label),
            variants: Vec::new(),
            start: None,
        }
    }

    /// Let the controller choose between multiple implementations of this task.
    ///
    /// The chosen variant is returned in [Demand::variant] by every call to [Task::begin].
    /// The controller only considers the variants of the first request for a task, so
    /// they should not change between tasks with the same label on the same connection.
    ///
    /// ```no_run
    /// # fn main() -> std::io::Result<()> {
    /// let mut connection = ecodynamic::connect(4)?;
    /// let mut task = ecodynamic::task(&mut connection, "sort").with_variants([1, 2]);
    ///
    /// let demand = task.begin()?;
    /// match demand.variant {
    ///     1 => { /* merge sort */ }
    ///     _ => { /* quick sort */ }
    /// }
    /// task.end()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_variants(mut self, variants: impl Into<Vec<i32>>) -> Self {
        self.variants = variants.into();
        self
    }

    pub fn begin(&mut self) -> io::Result<Demand> {
        // Send a signal to the controller that we are at the start of a task
        let request = self.build_request();
        self.connection.write(&request)?;

        // Read the controller's response, which contains the demand for this task
        let demand = self.connection.read();

        // Start measurements for this task
        let rapl = Rapl::new(false).unwrap();
        let now = Instant::now();
        self.start = Some((now, rapl));

        demand
    }

    /// Write measurements to the controller.
    ///
    /// Returns the sample for convenience.
    pub fn end(&mut self) -> io::Result<Sample> {
        let (time, energy) = self
            .start
            .take()
            .expect("Task must be started before ending");

        let sample = self.build_sample(time, energy);
        self.connection.write(&sample)?;

        Ok(sample)
    }

    fn build_request(&self) -> Request {
        Request {
            task_id: self.task,
            variants: self.variants.clone(),
            problem_size: None,
        }
    }

    fn build_sample(&self, runtime: Instant, energy: Rapl) -> Sample {
        Sample {
            task_id: self.task,
            runtime: runtime.elapsed().as_secs_f32(),
            energy: energy.elapsed().into_values().sum(),
            usertime: None,
        }
    }
}

fn hash_label(label: &str) -> i32 {
    let mut hasher = DefaultHasher::new();
    label.hash(&mut hasher);
    hasher.finish() as i32
}
