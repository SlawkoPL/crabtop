use std::{os::windows::process, thread, time::Duration};
use sysinfo::System;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal,
};

// CLI system utility manager

fn main() -> std::io::Result<()> {
    let mut sys = System::new().expect("error");

    // Pierwszy pomiar CPU przed pętlą
    sys.refresh_cpu_usage();
    thread::sleep(Duration::from_millis(200));
    terminal::enable_raw_mode()?;
    loop {
        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        _ => {}
                    }
                }
            }
        }
        
        sys.refresh_all();

        print!("\x1B[2J\x1B[1;1H");

        println!("CrabTOP 🦀 - your system utility manager\n");
        println!("🖥️ System: {:?}", System::name());
        println!("⚙️  Open processes: {}", sys.processes().len());
        println!("🧵 Threads: {}", sys.cpus().len());

        let used_ram = sys.used_memory() as f64 / 1_073_741_824.0
        ;
        let total_ram = sys.total_memory() as f64 / 1_073_741_824.0;

        println!("💻 CPU Usage: {:.1}%", sys.global_cpu_usage());
        println!("💾 RAM Usage: {:.1}% ({:.2} / {:.2} GB)", (used_ram / total_ram) * 100.0, used_ram, total_ram);

        let mut i = 0;

        println!();
        println!("💽 Active tasks:");

        for (pid, process) in sys.processes(){
            i = i+1;
            println!("PID: [{pid}], Name: {:?}, CPU Usage: {:?}", process.name(), process.cpu_usage());
            
            if i == 10{
                break;
            }
        }
        println!();
        println!("Press q to exit this app");

        thread::sleep(Duration::from_secs(1));
    }
    terminal::disable_raw_mode()?;
    Ok(())
}