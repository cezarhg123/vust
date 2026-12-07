//! Global log handler for vust
//! 
//! Call Log::init() at the start and then use Log::* functions

use std::{fs::File, io::Write, sync::{OnceLock, mpsc}};
use chrono::Local;

pub struct Log {
    sender: mpsc::Sender<Option<String>>,
}

pub static LOG: OnceLock<Log> = OnceLock::new();

impl Log {
    /// create global logging handler
    pub fn init() {
        if let Some(_) = LOG.get() {
            panic!("Log already initiated");
        }

        let current_time= Local::now();

        // create logs folder
        let _ = std::fs::create_dir("logs"); // ignore error because either i dont care about it or logs folder already exists, in which case i still dont care

        let (log_sender, log_receiver) = mpsc::channel::<Option<String>>();

        std::thread::spawn(move || {
            let mut file = File::create_new(current_time.format("logs/%Y-%m-%d %H-%M-%S.txt").to_string()).unwrap();

            while let Ok(log_msg) = log_receiver.recv() {
                if let Some(log_msg) = log_msg {
                    file.write_all(log_msg.as_bytes()).unwrap();
                } else {
                    break;
                }
            }
        });


        let _ = LOG.set(Log {
            sender: log_sender
        });
    }

    /// trys to log, if Log::init() isn't called before then nothing will happen
    pub fn log(msg: &str) {
        if let Some(log) = LOG.get() {
            let current_time = Local::now().format("%H:%M:%S%.6f").to_string();
            let log_msg = format!("[{}] {}\n", current_time, msg);

            print!("{}", log_msg);
            log.sender.send(Some(log_msg)).unwrap();
        }
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        self.sender.send(None).unwrap();
    }
}
