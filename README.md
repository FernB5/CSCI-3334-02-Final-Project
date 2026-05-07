# CSCI-3334-02-Final-Project
# CPU Dispatcher Simulation
## Project Summary
This project simulates a CPU task dispatcher using Rust. The simulation compares two scheduling strategies:

1. **FIFO Scheduler**
The FIFO scheduler processes tasks in the order they arrive. If the first task in the queue cannot fit within the CPU limit, the dispatcher waits until enough CPU becomes available.

2. **Optimized Scheduler**
The optimized scheduler looks through the waiting queue and chooses tasks that better fit the remaining CPU capacity. The goal is to improve total runtime and average CPU usage by combining CPU-heavy and IO-heavy tasks more efficiently.

The simulation uses 1000 randomly generated tasks. Each task has a 70% chance of being an IO task and a 30% chance of being a CPU task. A fixed random seed is used so that both FIFO and Optimized are tested on the same workload.

## Task Model
Each task has:

- An ID number
- A task type: IO or CPU
- An arrival time
- A fixed duration of 200 ms

Task CPU costs:

| Task Type | CPU Cost |
|---|---:|
| IO Task | 10% |
| CPU Task | 35% |

Simulation settings:

| Setting | Value |
|---|---:|
| Number of tasks | 1000 |
| Task arrival interval | 20 ms |
| Task duration | 200 ms |
| Monitor interval | 10 ms |
| Max workers | 8 |
| CPU limit | 100% |

## Build and Run Instructions
Make sure Rust and Cargo are installed.

To build the project:

```bash
cargo build
```

To run the project:

```bash
cargo run
```

## Saving Experiment Output Instructions
To save terminal output into a text file:

```bash
cargo run --quiet > experiment_output.txt
```

It includes the printed metrics for both FIFO and Optimized runs, especially total runtime and average CPU usage.

The program also creates two CSV monitor files:

```text
monitor_fifo.csv
monitor_optimized.csv
```

The CSV files contain monitor samples from the simulation, including CPU usage, active workers, queue length, and completed tasks over time.

The most important comparison is between total runtime and average CPU usage.

## Design Summary
The simulation works in time steps of 10 ms. At each step:

1. New tasks arrive and are added to the queue.
2. Running tasks that have reached 200 ms are marked complete.
3. The dispatcher assigns waiting tasks to available workers.
4. The monitor records CPU usage, active workers, queue length, and completed tasks.

The FIFO strategy only checks the front of the queue. The optimized strategy checks for tasks that better fit the remaining CPU budget. This allows the optimized scheduler to keep CPU usage closer to the 100% cap.

The optimized scheduler attempts to use combinations such as:

```bash
2 CPU tasks + 3 IO tasks = 100% CPU usage
```

because

```text
2 CPU tasks = 70%
3 IO tasks = 30%
Total   = 100%
```

This helps improve CPU utilization compared to FIFO

## Random Task Generation
This project uses the `rand` crate to generate tasks randomly.

Each task is generated independently:

```text
70% chance = IO task
30% chance = CPU task
```

A fixed seed is used so the results are repeatable. This also ensures FIFO and Optimized are tested using the same task list.

To try a different workload, change the seed in `main.rs` line 96:

```rust
let tasks = generate_tasks(seed);
```

## Tool Use Disclosure
I used the following tools while working on this project:

- Github Codespaces Rust compiler and Cargo for building, running, and testing the program.
- The `rand` crate for random task generation.
- ChatGPT for help with debugging, code structure, and improving the scheduler design.

One piece of advice I accepted was to use a fixed random seed with the `rand` crate. This made the task generation random but repeatable, which keeps the FIFO and Optimized comparison fair.

One piece of advice I rejected was trying to force my output to exactly match the professor’s example numbers. Since the tasks are randomly generated, the exact number of IO and CPU tasks can vary. Instead, I focused on matching the required behavior: comparing total runtime, average CPU usage, and overall scheduler performance.