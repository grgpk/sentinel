fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hostname = read_hostname()?;

    let seconds = read_uptime_seconds()?;
    let uptime = format_uptime(seconds);

    println!("HOST");
    println!("hostname: {hostname}");
    println!("{uptime}");

    Ok(())
}

fn read_hostname() -> Result<String, std::io::Error> {
    let raw = std::fs::read_to_string("/proc/sys/kernel/hostname")?;

    Ok(raw.trim().to_string())
}

fn read_uptime_seconds() -> Result<f64, Box<dyn std::error::Error>> {
    let raw = std::fs::read_to_string("/proc/uptime")?;

    let first = raw.split_whitespace().next().ok_or("empty /proc/uptime")?;

    let seconds: f64 = first.parse()?;

    Ok(seconds)
}

fn format_uptime(seconds: f64) -> String {
    let total = seconds as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;

    format!("uptime: {hours}h {mins}m")
}
