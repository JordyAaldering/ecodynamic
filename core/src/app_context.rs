use std::{collections::HashMap, io, num::NonZeroUsize};

use ecodynamic_api::{Demand, Request, Sample};

use crate::{Controller, Letterbox};

/// Each application context is a mapping from a unique identifier of the 'task' that is being controller
/// to a `Letterbox` that tracks the recent samples for that task, and the controller that is managing that task.
/// The letterbox is updated every sample, whereas the controller is typically evolved when the letterbox is full.
pub struct ApplicationContext<C, F>
where
    C: Controller,
    F: Fn(&Request) -> C,
{
    letterbox_size: NonZeroUsize,
    build_controller: F,
    context: HashMap<i32, (Letterbox, C)>,
}

impl<C, F> ApplicationContext<C, F>
where
    C: Controller,
    F: Fn(&Request) -> C,
{
    /// The controller of a task is built from the first request for that task.
    /// Later requests for the same task do not rebuild it, even if e.g. their variants differ.
    pub fn new(letterbox_size: NonZeroUsize, build_controller: F) -> Self {
        Self {
            letterbox_size,
            build_controller,
            context: HashMap::new(),
        }
    }

    pub fn current(&mut self, request: &Request) -> io::Result<(usize, &mut C)> {
        self.context
            .get_mut(&request.task_id)
            .map(|(letterbox, controller)| (letterbox.len(), controller))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("requested unknown task {}", request.task_id),
                )
            })
    }

    pub fn request(&mut self, request: &Request) -> Demand {
        let (letterbox, controller) = self.context.entry(request.task_id).or_insert_with(|| {
            log::debug!("Instantiating task {}", request.task_id);
            let letterbox = Letterbox::new(self.letterbox_size);
            let controller = (self.build_controller)(request);
            (letterbox, controller)
        });
        let index = letterbox.len();
        controller.request(index)
    }

    pub fn push(&mut self, sample: Sample) -> io::Result<()> {
        let (letterbox, controller) = self.context.get_mut(&sample.task_id).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("received sample for unknown task {}", sample.task_id),
            )
        })?;
        if let Some(samples) = letterbox.push(sample) {
            controller.evolve(samples);
        }
        Ok(())
    }
}
