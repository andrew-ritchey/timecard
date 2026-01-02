use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about=None)]

struct Args {
    #[arg(short, long)]
    name: String,

    #[arg(short, long)]
    jobid: Option<String>,

    #[arg(short, long, default_value_t = false)]
    clockin: bool,
}


fn main() {
    let args = Args::parse();

    if args.clockin{
        match args.jobid {
            Some(jobid) => println!("Clocking {0} into {1}", args.name, jobid),
            None => println!("Argument --jobid required to clock in {0}.", args.name),
        }
        
    } else {
        println!("Clocking {0} out", args.name);
    }
}
