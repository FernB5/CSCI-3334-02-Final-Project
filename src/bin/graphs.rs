use plotters::prelude::*;
use std::error::Error;
use std::fs;

#[derive(Debug)]
struct MonitorRow {
    time_ms: u32,
    cpu_used_percent: u32,
    active_workers: u32,
    queue_len: u32,
    completed: u32,
}

fn main() -> Result<(), Box<dyn Error>> {
    let fifo = read_monitor_csv("monitor_fifo.csv")?;
    let optimized = read_monitor_csv("monitor_optimized.csv")?;

    make_graph(
        &fifo,
        &optimized,
        "cpu_used_percent",
        "CPU Used (%)",
        "CPU Usage Over Time",
        "cpu_usage_comparison.png",
    )?;

    make_graph(
        &fifo,
        &optimized,
        "active_workers",
        "Active Workers",
        "Active Workers Over Time",
        "active_workers_comparison.png",
    )?;

    make_graph(
        &fifo,
        &optimized,
        "queue_len",
        "Queue Length",
        "Queue Length Over Time",
        "queue_length_comparison.png",
    )?;

    make_graph(
        &fifo,
        &optimized,
        "completed",
        "Completed Tasks",
        "Completed Tasks Over Time",
        "completed_tasks_comparison.png",
    )?;

    println!("Graphs created:");
    println!("  cpu_usage_comparison.png");
    println!("  active_workers_comparison.png");
    println!("  queue_length_comparison.png");
    println!("  completed_tasks_comparison.png");

    Ok(())
}

fn read_monitor_csv(path: &str) -> Result<Vec<MonitorRow>, Box<dyn Error>> {
    let contents = fs::read_to_string(path)?;
    let mut rows = Vec::new();

    for line in contents.lines().skip(1) {
        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() != 5 {
            continue;
        }

        rows.push(MonitorRow {
            time_ms: parts[0].parse()?,
            cpu_used_percent: parts[1].parse()?,
            active_workers: parts[2].parse()?,
            queue_len: parts[3].parse()?,
            completed: parts[4].parse()?,
        });
    }

    Ok(rows)
}

fn make_graph(
    fifo: &[MonitorRow],
    optimized: &[MonitorRow],
    column: &str,
    y_label: &str,
    title: &str,
    output_file: &str,
) -> Result<(), Box<dyn Error>> {
    let fifo_points = get_points(fifo, column);
    let optimized_points = get_points(optimized, column);

    let max_time = fifo
        .iter()
        .chain(optimized.iter())
        .map(|row| row.time_ms)
        .max()
        .unwrap_or(1);

    let max_y = fifo_points
        .iter()
        .chain(optimized_points.iter())
        .map(|(_, y)| *y)
        .max()
        .unwrap_or(1)
        + 10;

    let root = BitMapBackend::new(output_file, (1000, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(45)
        .y_label_area_size(55)
        .build_cartesian_2d(0u32..max_time, 0u32..max_y)?;

    chart
        .configure_mesh()
        .x_desc("Time (ms)")
        .y_desc(y_label)
        .draw()?;

    chart
        .draw_series(LineSeries::new(fifo_points, &BLUE))?
        .label("FIFO")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 25, y)], &BLUE));

    chart
        .draw_series(LineSeries::new(optimized_points, &RED))?
        .label("Optimized")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 25, y)], &RED));

    chart
        .configure_series_labels()
        .background_style(&WHITE)
        .border_style(&BLACK)
        .draw()?;

    root.present()?;

    Ok(())
}

fn get_points(rows: &[MonitorRow], column: &str) -> Vec<(u32, u32)> {
    rows.iter()
        .map(|row| {
            let y = match column {
                "cpu_used_percent" => row.cpu_used_percent,
                "active_workers" => row.active_workers,
                "queue_len" => row.queue_len,
                "completed" => row.completed,
                _ => 0,
            };

            (row.time_ms, y)
        })
        .collect()
}