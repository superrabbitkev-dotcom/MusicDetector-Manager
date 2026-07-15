#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use sysinfo::{Pid, ProcessStatus, System};

#[derive(Serialize)]
struct ProcessInfo {
    pid: u32,
    name: String,
    cpu_usage: f32,
    memory_usage: u64,
    status: String,
}

#[derive(Serialize)]
struct SystemSnapshot {
    processes: Vec<ProcessInfo>,
    total_cpu: f32,
    used_memory: u64,
    total_memory: u64,
}

#[tauri::command]
fn fetch_processes() -> SystemSnapshot {
    let mut sys = System::new_all();
    sys.refresh_all();

    let total_cpu = sys.global_cpu_usage();
    let used_memory = sys.used_memory();
    let total_memory = sys.total_memory();

    let mut process_list = Vec::new();

    for (pid, process) in sys.processes() {
        let status_str = match process.status() {
            ProcessStatus::Run => "Running",
            ProcessStatus::Sleep => "Sleeping",
            ProcessStatus::Idle => "Idle",
            _ => "Background System",
        };

        process_list.push(ProcessInfo {
            pid: pid.as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            cpu_usage: process.cpu_usage(),
            memory_usage: process.memory(),
            status: status_str.to_string(),
        });
    }

    SystemSnapshot {
        processes: process_list,
        total_cpu,
        used_memory,
        total_memory,
    }
}

#[tauri::command]
fn kill_process(pid: u32) -> bool {
    let sys = System::new_all();
    if let Some(process) = sys.process(Pid::from(pid as usize)) {
        return process.kill();
    }
    false
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![fetch_processes, kill_process])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}