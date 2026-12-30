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
}

#[must_use = "the active task must be ended to report its measurement"]
pub struct ActiveTask<'a> {
    connection: &'a mut Connection,
    task: i32,
    demand: Demand,
    start: Instant,
    energy: Rapl,
}

impl<'a> Task<'a> {
    pub fn new(connection: &'a mut Connection, label: &str) -> Self {
        Self {
            connection,
            task: hash_label(label),
            variants: Vec::new(),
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
    /// let task_run = task.begin()?;
    /// match task_run.demand().variant {
    ///     1 => { /* merge sort */ }
    ///     _ => { /* quick sort */ }
    /// }
    /// task_run.end()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_variants(mut self, variants: impl Into<Vec<i32>>) -> Self {
        self.variants = variants.into();
        self
    }

    pub fn begin(&mut self) -> io::Result<ActiveTask<'_>> {
        let request = self.build_request();
        self.connection.write(&request)?;
        let demand = self.connection.read()?;
        let energy = Rapl::new(false).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "RAPL measurements are unavailable",
            )
        })?;

        Ok(ActiveTask {
            connection: self.connection,
            task: self.task,
            demand,
            start: Instant::now(),
            energy,
        })
    }

    fn build_request(&self) -> Request {
        Request {
            task_id: self.task,
            variants: self.variants.clone(),
            problem_size: None,
        }
    }
}

impl ActiveTask<'_> {
    pub fn demand(&self) -> &Demand {
        &self.demand
    }

    /// Write measurements to the controller and return the sample for convenience.
    pub fn end(self) -> io::Result<Sample> {
        let sample = Sample {
            task_id: self.task,
            runtime: self.start.elapsed().as_secs_f32(),
            energy: self.energy.elapsed().into_values().sum(),
            usertime: None,
        };
        self.connection.write(&sample)?;
        Ok(sample)
    }
}

fn hash_label(label: &str) -> i32 {
    let mut hasher = DefaultHasher::new();
    label.hash(&mut hasher);
    hasher.finish() as i32
}
