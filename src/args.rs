use clap::{Parser, ValueEnum};

#[derive(Parser)]
pub struct Args {
    #[arg(short, long)]
    #[arg(
        name = "time",
        help = "Positive integer followed by a time unit (s, m, h) or 'now'.\n[examples: now, 30s, 1m, 1h]"
    )]
    pub set_timer: String,

    #[arg(short, long, name = "operation", value_enum)]
    pub operation: Operation,
}

#[derive(Clone, ValueEnum)]
pub enum Operation {
    Shutdown,
    Reboot,
    Hibernate,
    #[cfg(target_os = "linux")]
    Sleep,
}