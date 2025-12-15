pub mod args;
pub mod timer;
pub mod executor;

pub fn run() {
    use args::Args;
    use executor::execute;
    use timer::parse_timer;
    use clap::Parser;

    let args = Args::parse();

    let time = parse_timer(args.set_timer);
    let timer = match time {
        Ok(t) => t,
        Err(err) => {
            eprintln!("{err}.\n\nFor more information, try '--help'");
            return;
        }
    };

    execute(timer, args.operation);
}