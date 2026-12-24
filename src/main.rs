use sysinfo::{ Disks, System };
use std::{ io::{ self, Write }, thread, time::{ Duration, Instant } };

const RESET: &str = "\x1b[0m";
const BLUE: &str = "\x1b[38;2;156;190;255m";
const GRAY: &str = "\x1b[90m";
const WHITE: &str = "\x1b[97m";
const GREEN: &str = "\x1b[38;2;117;214;161m";
const YELLOW: &str = "\x1b[93m";
const RED: &str = "\x1b[91m";

fn progress_bar(value: f64, width: usize) -> String {
    let value = value.clamp(0.0, 100.0);
    let filled = ((value / 100.0) * (width as f64)).round() as usize;

    let color = match value {
        v if v >= 85.0 => RED,
        v if v >= 60.0 => YELLOW,
        _ => BLUE,
    };

    format!("{}{}{}{}{}", color, "█".repeat(filled), GRAY, "░".repeat(width - filled), RESET)
}

fn smooth(current: f64, target: f64) -> f64 {
    current + (target - current) * 0.15
}

fn gb(bytes: u64) -> f64 {
    (bytes as f64) / 1_073_741_824.0
}

fn section(name: &str) {
    println!("\n  {BLUE}{name}{RESET}");
    println!("  {GRAY}{}{RESET}", "─".repeat(54));
}

fn main() {
    let mut sys = System::new_all().expect("Failed system");
    let mut disks = Disks::new_with_refreshed_list().expect("Failed disks");

    let os = System::name().unwrap_or("Unknown".into());
    let version = System::os_version().unwrap_or("Unknown".into());
    let kernel = System::kernel_version().unwrap_or("Unknown".into());

    let frames = ["◐", "◓", "◑", "◒"];

    let mut frame = 0usize;
    let mut cpu_display = 0.0;
    let mut ram_display = 0.0;
    let mut last_refresh = Instant::now();

    let start = Instant::now();

    print!("\x1b[2J\x1b[H");

    loop {
        if last_refresh.elapsed() >= Duration::from_secs(1) {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            disks.refresh(true);

            last_refresh = Instant::now();
        }

        let cpu_usage = sys.global_cpu_usage() as f64;
        let total_ram = sys.total_memory();
        let used_ram = sys.used_memory();

        let ram_usage = if total_ram > 0 {
            ((used_ram as f64) / (total_ram as f64)) * 100.0
        } else {
            0.0
        };

        cpu_display = smooth(cpu_display, cpu_usage);
        ram_display = smooth(ram_display, ram_usage);

        print!("\x1b[H");

        println!();
        println!("  {WHITE}\x1b[1mS Y S T E M  /  M O N I T O R{RESET}");

        println!(
            "  {GREEN}{} LIVE{RESET}  {GRAY}Hardware telemetry{RESET}",
            frames[(frame / 3) % frames.len()]
        );

        section("OPERATING SYSTEM");

        println!("  {GRAY}System    {WHITE}{os}{RESET}");
        println!("  {GRAY}Version   {WHITE}{version}{RESET}");
        println!("  {GRAY}Kernel    {WHITE}{kernel}{RESET}");

        section("PROCESSOR");

        if let Some(cpu) = sys.cpus().first() {
            println!("  {WHITE}{}{RESET}", cpu.brand());
        }

        println!("  {GRAY}{} logical CPUs{RESET}", sys.cpus().len());

        println!("  {}  {WHITE}{:>5.1}%{RESET}", progress_bar(cpu_display, 36), cpu_usage);

        section("MEMORY");

        println!("  {WHITE}{:.2} / {:.2} GiB{RESET}", gb(used_ram), gb(total_ram));

        println!("  {}  {WHITE}{:>5.1}%{RESET}", progress_bar(ram_display, 36), ram_usage);

        section("STORAGE");

        for disk in disks.iter() {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);

            let usage = if total > 0 { ((used as f64) / (total as f64)) * 100.0 } else { 0.0 };

            println!(
                "  {WHITE}{}{RESET}  {GRAY}{}{RESET}",
                disk.mount_point().display(),
                disk.name().to_string_lossy()
            );

            println!("  {}  {WHITE}{:>5.1}%{RESET}", progress_bar(usage, 36), usage);

            println!(
                "  {GRAY}{:.1} GiB available / {:.1} GiB total{RESET}\n",
                gb(available),
                gb(total)
            );
        }

        println!("  {GRAY}{}{RESET}", "─".repeat(54));

        println!("  {GRAY}Session: {}s  ·  Ctrl+C to exit{RESET}", start.elapsed().as_secs());

        print!("\x1b[J");
        io::stdout().flush().unwrap();

        frame = frame.wrapping_add(1);

        thread::sleep(Duration::from_millis(50));
    }
}
