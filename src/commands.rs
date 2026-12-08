use crate::{ScheduleTime, Event, EventKind, State, parse_relative_time, parse_absolute_time, parse_time_of_day, get_unused_id, add_to_schedule, reset_rtc_alarm, retrieve_saved_schedule, load_state, save_state, write_to_rtc};
use chrono_humanize::HumanTime;
use anyhow::{Context, bail};
use chrono::{DateTime, Utc};
use crate::time::is_less_than_month;
use crate::schedule::{Schedule, remove_state};


pub fn schedule_event (time: String, date: Option<String>) -> anyhow::Result<()>{
    let parsed_time: ScheduleTime;

    match date {
        // If date is provided in the format MM/DD/YY add it to provided NaiveTime
        Some(date) => {
            // Absolute Time - Provided Date
            parsed_time = parse_absolute_time(&time, &date)
                .context("Parsing time failed")?;
        },
        // Otherwise treat the time as relative or a time of day
        None => {
            if time.contains("+") {
                parsed_time = parse_relative_time(&time)
                    .context("Parsing Relative Time Failed")?;
            } else {
                // Parse Next Occurence
                parsed_time = parse_time_of_day(&time)
                    .context("Parsing Time Of Day Failed")?;
            }
        }
    }
    let resulting_datetime: DateTime<chrono::Utc> = parsed_time.to_datetime(chrono::Utc::now());
    
    if !is_less_than_month(Utc::now(), resulting_datetime)? {
        bail!("Next occurence must be within one month")
    }

    let new_event = Event {
        id: get_unused_id()?,
        kind: EventKind::Once(resulting_datetime),
    };


    add_to_schedule(new_event)?;

    refresh_events()
}

pub fn cancel_event(cancel_next: bool) -> anyhow::Result<()>{

    if cancel_next {
        let _ = reset_rtc_alarm().context("Write 0 to wakealarm failed");
        //GET ALARM
        println!("Alarm canceled");
    } else {
        // Show alarm options
    }
    Ok(())
}

pub fn refresh_events() -> anyhow::Result<()> {
    // Remove all events already passed 
    let mut saved_schedule: Schedule = retrieve_saved_schedule()?;
    saved_schedule.remove_events(None)?;
    saved_schedule.push_schedule()?;



    let state_if_any: Result<State, anyhow::Error> = load_state();

    // Check if state exists, then clear current state and rtc if the state is outdated.
    if let Ok(state) = state_if_any.as_ref() && !state.clear_if_outdated(Utc::now()).unwrap_or(false) {
            bail!("Saved state is still valid. Skipping refresh")
    }

    // No state or outdated state

    let alarm_list = saved_schedule.events;
    
    if alarm_list.is_empty() {
        bail!("No saved alarms. Skipping refresh")
    }

    // Create states from saved alarms then select the soonest one
    let next_alarm_state: State = alarm_list
        .iter()
        .map(|event| 
            State {
                id: event.id,
                event: event.clone(), 
                scheduled_datetime: event.resolve(Utc::now())
                    .unwrap()
                    .datetime
            })
        .min_by_key(|state| state.scheduled_datetime)
        .context("No next alarm found")?;


    // If a saved state exists, check if it's scheduled before the proposed time.
    // If if is, do not update.
    if let Ok(saved_state) = state_if_any 
        && saved_state.scheduled_datetime < next_alarm_state.scheduled_datetime {
            bail!("Current rtc is before nearest event. Keeping")
    }

    // Outdated or no state found.

    
    // Log and write chosen next alarm
    save_state(&next_alarm_state)?;

    write_to_rtc(next_alarm_state.scheduled_datetime)?;

    println!("Alarm scheduled for {}", HumanTime::from(next_alarm_state.scheduled_datetime));

    Ok(())
}

pub fn remove_all_events() -> anyhow::Result<()> {
    
    let empty_schedule: Schedule = Schedule::new();
    empty_schedule.push_schedule()?;
    remove_state()?;
    
    Ok(())
}

pub fn remove_event(index: u64) -> anyhow::Result<()> {
    let mut current_schedule = retrieve_saved_schedule()?;

    let current_state = load_state()?;

    current_schedule.remove_events(Some(index))?;
    current_schedule.push_schedule()?;

    if current_state.id == index {
        // Refresh state with new event if we deleted the current one
        remove_state()?;
        refresh_events()?;
    }

    Ok(())
}
