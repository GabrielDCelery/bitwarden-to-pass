pub mod read_secrets_export;
// use clap::Parser;
//
// /// Simple program to greet a person
// #[derive(Parser, Debug)]
// #[command(version, about, long_about = None)]
// struct Args {
//     /// Name of the person to greet
//     #[arg(short, long)]
//     name: String,
//
//     /// Number of times to greet
//     #[arg(short, long, default_value_t = 1)]
//     count: u8,
// }

fn main() {
    let result = crate::read_secrets_export::read_secrets_export("bitwarden_export.json");
    match result {
        Ok(content) => println!("{:?}", content),
        Err(e) => println!("{}", e),
    }

    // let args = Args::parse();
    //
    // for _ in 0..args.count {
    //     println!("Hello {}!", args.name);
    // }
}
