use std::{io, time::Duration};

use actix_web::rt;

use crate::AppState;

use super::scan_library;

pub fn start_scheduled_indexer(state: &AppState) -> io::Result<()> {
    let config = state.get_config()?;
    let state = state.clone();

    rt::spawn(async move {
        loop {
            let s = state.clone();

            match rt::task::spawn_blocking(move || scan_library(s)).await {
                Ok(Ok(_)) => (),
                Ok(Err(e)) => println!("{}", e),
                Err(e) => println!("Scan task failed: {}", e),
            }

            rt::time::sleep(Duration::from_secs(config.scan_interval)).await;
        }
    });

    Ok(())
}
