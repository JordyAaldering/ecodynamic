## Rust client library

Lets an application receive resource recommendations from a controller, such as `genetic` or `delta`.

### Usage

Wrap each repeated task in `begin` and `end`:

```rust
let mut connection = ecodynamic::connect(max_threads)?;
let mut task = ecodynamic::task(&mut connection, "sort")
    .with_variants([1, 2]); // Optional: implementations to choose from

loop {
    let task_run = task.begin()?;
    // Run the task using `task_run.demand().num_threads` and
    // `task_run.demand().variant`
    task_run.end()?;
}
```

Runtime and energy are measured between `begin` and `end`.
Energy is measured using RAPL, which may require elevated permissions.

Controllers without variant selection always return variant 0, so make sure to handle it.

### Communication

The client and controller exchange lines of JSON over a Unix domain socket (`/tmp/mtd_letterbox`):

| When | Direction | Message |
|---|---|---|
| `connect` | client → controller | `{"pid":123,"max_threads":4}` |
| `begin` | client → controller | `{"task_id":1,"variants":[1,2]}` |
| `begin` | controller → client | `{"num_threads":4,"variant":2}` |
| `end` | client → controller | `{"task_id":1,"energy":3.4,"runtime":0.17}` |

The controller uses the measurements to improve its next recommendations.
Power limits are applied system-wide by the controller itself, and are not sent to the client.

### Example

The [example](examples/client.rs) repeatedly sorts a list, and lets the controller choose between merge sort and quicksort.

First start a controller from the root of the repository.
Here we use `genetic`, which needs [some configuration](../genetic/README.md) and permission to set power limits:

```bash
cargo build --release -p genetic
sudo DO_VARIANT_CONTROL=true ./target/release/genetic
```

Then, in another terminal:

```bash
cargo run --release -p ecodynamic --example client
```
