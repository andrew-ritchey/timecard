use clap::Parser;
use surrealdb::engine::remote::ws::Ws;
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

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

#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    let args = Args::parse();

    if args.clockin{
        match args.jobid {
            Some(jobid) => println!("Clocking {0} into {1}", args.name, jobid),
            None => println!("Argument --jobid required to clock in {0}.", args.name),
        }
        
    } else {
        println!("Clocking {0} out", args.name);
    }
    
    let db: Surreal<_> = Surreal::new::<Ws>("127.0.0.1:8000").await?;
    db.signin(Root {
        username: "root",
        password: "root",
    }).await?;

    db.use_ns("ritchey_consulting").use_db("timecard").await?;
    
    let query = db.query("SELECT * FROM time_log;").await?;
    dbg!(query);
    Ok(())
}
