use crate::args::Operation;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[cfg(target_os = "windows")]
pub fn execute(mut time: u64, operation: Operation) {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    let mut cmd = Command::new("shutdown");
    match operation {
        Operation::Shutdown => {
            cmd.arg("/s").arg("/t").arg("0");
            println!("System will shutdown in {time} seconds. Use Ctrl+C to cancel.");
        }
        Operation::Reboot => {
            cmd.arg("/r").arg("/t").arg("0");
            println!("System will reboot in {time} seconds. Use Ctrl+C to cancel.");
        }
        Operation::Hibernate => {
            cmd.arg("/h");
            println!(
                "System will go into hibernation mode in {time} seconds. Use Ctrl+C to cancel."
            );
        }
        #[cfg(target_os = "linux")]
        Operation::Sleep => unreachable!(),
    }

    while running.load(Ordering::SeqCst) && time > 0 {
        thread::sleep(Duration::from_secs(1));
        time -= 1;
    }
    if time == 0 {
        if let Err(e) = cmd.spawn() {
            eprintln!("error: {}", e);
        }
    } else {
        println!("\nOperation has been cancelled.");
    }
}

#[cfg(target_os = "linux")]
pub fn execute(mut time: u64, operation: Operation) {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    let mut cmd = Command::new("systemctl");
    match operation {
        Operation::Shutdown => {
            cmd.arg("poweroff");
            println!("System will shutdown in {time} seconds. Use Ctrl+C to cancel.");
        }
        Operation::Reboot => {
            cmd.arg("reboot");
            println!("System will reboot in {time} seconds. Use Ctrl+C to cancel.");
        }
        Operation::Hibernate => {
            cmd.arg("hibernate");
            println!(
                "System will go into hibernation mode in {time} seconds. Use Ctrl+C to cancel."
            );
        }
        Operation::Sleep => {
            cmd.arg("suspend");
            println!("System will go into sleep mode in {time} seconds. Use Ctrl+C to cancel.");
        }
    }

    while running.load(Ordering::SeqCst) && time > 0 {
        thread::sleep(Duration::from_secs(1));
        time -= 1;
    }
    if time == 0 {
        if let Err(e) = cmd.spawn() {
            eprintln!("error: {}", e);
        }
    } else {
        println!("\nOperation has been cancelled.");
    }
}