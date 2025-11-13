use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// Path to the transaction records csv file
    #[arg(value_name = "TRANSACTION CSV DATA")]
    pub input: String,
}
