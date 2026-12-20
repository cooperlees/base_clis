use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::debug;
use tracing::error;
use tracing::info;

const LONG_ABOUT: &str = "This is a base CLI to use with new rust projects";

#[derive(Debug, clap::Args)]
struct LuckyNumberArgs {
    /// Lucky numbers to select from
    numbers: Vec<i64>,

    /// Only consider odd numbers lucky
    #[arg(short)]
    odd: bool,
}

// Clap CLI Args struct with metadata in help output.
// N.B. Plain comment, not a doc comment: clap would use a doc comment as `about`.
#[derive(Debug, Parser)]
#[command(author, version, about = LONG_ABOUT, long_about = LONG_ABOUT)]
struct Args {
    /// Number that brings you luck
    #[arg(short, long, default_value_t = 69)]
    a_lucky_number: i64,

    #[command(subcommand)]
    command: Command,

    /// Adjust the console log-level
    #[arg(long, short, value_enum, ignore_case = true, default_value_t = rs::LogLevels::Info)]
    log_level: rs::LogLevels,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print your lucky number
    LuckyNumber(LuckyNumberArgs),
}

fn main() -> Result<()> {
    let args = Args::parse();
    rs::setup_logging(args.log_level.into());

    info!("Cooper's amazing base CLI. Args: {:?}", args);
    debug!("Debug logging enabled");

    match args.command {
        Command::LuckyNumber(ln_args) => {
            if ln_args.numbers.contains(&args.a_lucky_number) {
                println!("Fuck yeah, {} is always lucky!", args.a_lucky_number);
                return Ok(());
            }
            match ln_args.numbers.last() {
                Some(&aln) => {
                    if ln_args.odd && aln % 2 != 0 {
                        println!("{aln} is odd and lucky!")
                    } else {
                        println!("{aln} is lucky!");
                    }
                }
                None => {
                    error!("No fucking lucky number ... Give me some numbers!");
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Args::command().debug_assert();
    }

    #[test]
    fn parse_defaults() {
        let args = Args::try_parse_from(["rs", "lucky-number", "1", "2"]).unwrap();
        assert_eq!(args.a_lucky_number, 69);
        assert!(matches!(args.log_level, rs::LogLevels::Info));
        let Command::LuckyNumber(ln) = args.command;
        assert_eq!(ln.numbers, vec![1, 2]);
        assert!(!ln.odd);
    }

    #[test]
    fn log_level_ignores_case() {
        let args = Args::try_parse_from(["rs", "-l", "DEBUG", "lucky-number"]).unwrap();
        assert!(matches!(args.log_level, rs::LogLevels::Debug));
    }
}
