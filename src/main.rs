mod time;
mod schedule;
mod commands;

use std::{path::Path};

pub use time::{ScheduleTime, parse_relative_time, parse_absolute_time, parse_time_of_day};
use schedule::{write_to_rtc, reset_rtc_alarm};
use clap::{Parser, Subcommand};
use anyhow::{Context, bail};
use constcat::concat;

use crate::schedule::{Event, EventKind, ResolvedEvent, State, add_to_schedule, get_unused_id, load_state, retrieve_saved_schedule, save_state};
use commands::{schedule_event, cancel_event, refresh_events, remove_all_events, remove_event};




#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Schedule a one-time or repeating wake event
    Schedule {
        time: String, 

        date: Option<String>
    },

    Cancel {
        #[arg(short = 'n', long = "next")]
        cancel_next: bool
    },
    Refresh,
    Remove {
        #[arg(short = 'a', long = "all")]
        is_all: bool,

        index: Option<u64>
    }
}

const CONFIG_FILE: &str = "/etc/wakectl.toml";
const STATE_DIRECTORY: &str = "/var/lib/wakectl/";
pub const SCHEDULES_FILE: &str = concat!(STATE_DIRECTORY, "schedules.toml");
const STATE_FILE: &str = concat!(STATE_DIRECTORY, "state.toml");

fn check_save_files_exist() -> anyhow::Result<()>{
    // Ensure config/state files exist.
    if Path::try_exists(Path::new(CONFIG_FILE)).is_ok_and(|x| x){
        //TODO Load config
    }

    std::fs::create_dir_all(STATE_DIRECTORY)
        .context("Could not create config directory. Ensure elevated permissions are used")?;

    match Path::try_exists(Path::new(SCHEDULES_FILE)) {
        Ok(false) => {
            std::fs::File::create(SCHEDULES_FILE)?;
        },
        Err(error) => { bail!("Could not confirm scheduling file exists. Ensure elevated permissions are used {}", error)},
        _ => {}
    };

    match Path::try_exists(Path::new(STATE_FILE)) {
        Ok(false) => {
            std::fs::File::create(STATE_FILE)?;
        },
        Err(error) => { bail!("Could not confirm state file exists. Ensure elevated permissions are used {}", error)},
        _ => {}
    };

    Ok(())

}


fn main() -> anyhow::Result<()> {

    check_save_files_exist()?;

    let cli_inputs = Cli::parse();

    // println!("{:?}", cli_inputs.command);
    
    match cli_inputs.command {
        Commands::Schedule { time, date} => {
            schedule_event(time, date)
        },
        Commands::Cancel {cancel_next} => {
            cancel_event(cancel_next)
        },
        Commands::Refresh => {
            refresh_events()
        },
        Commands::Remove { is_all, index } => {
            if is_all {
                remove_all_events()
            } else {
                match index {
                    None => bail!("Must specify --all or an index to remove"),
                    Some(i) => {
                        remove_event(i)
                    }
                }
            }

        }
    }
}
