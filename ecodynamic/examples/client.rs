use std::{hint::black_box, io};

/// Identifiers of the sorting algorithms the controller can choose from.
const MERGE_SORT: i32 = 1;
const QUICK_SORT: i32 = 2;

/// Generate pseudo-random numbers using a linear congruential generator.
fn generate(len: usize) -> Vec<u64> {
    let mut state: u64 = 42;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state >> 32
        })
        .collect()
}

/// Some long-running, repeated task we want to control, which has multiple implementations.
fn sort(xs: &mut [u64], variant: i32) {
    match variant {
        // The standard library's stable sort is based on merge sort
        MERGE_SORT => xs.sort(),
        // The standard library's unstable sort is based on quicksort.
        // Also the fallback, as controllers without variant selection always return variant 0
        _ => xs.sort_unstable(),
    }
}

fn main() -> io::Result<()> {
    // This would normally be derived, for example from an environment variable
    let max_threads = 4;

    let mut connection = ecodynamic::connect(max_threads)?;

    let mut task =
        ecodynamic::task(&mut connection, "sort").with_variants([MERGE_SORT, QUICK_SORT]);

    let unsorted = generate(10_000_000);

    loop {
        // Copy the input before starting the task, so that this is not included in the measurements
        let mut xs = unsorted.clone();

        let task_run = task.begin()?;
        // Here we would also use the demand to configure the number of threads
        println!("Demand: {:?}", task_run.demand());

        sort(black_box(&mut xs), task_run.demand().variant);
        black_box(&xs);

        let sample = task_run.end()?;
        // The sample is returned for debugging purposes, but otherwise no further action is needed
        println!("Sample: {sample:?}");
    }
}
