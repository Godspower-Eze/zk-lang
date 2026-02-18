use clap::Parser;
use ark_bn254::Fr;
use ark_ff::Field;

mod token;
mod lexer;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    name: String,
}

fn main() {
    let args = Args::parse();
    println!("Hello {}!", args.name);

    // Verify Arkworks (Math)
    let a = Fr::from(2);
    let b = Fr::from(3);
    let c = a + b;
    println!("ZK Math Check: 2 + 3 = {}", c);
}
