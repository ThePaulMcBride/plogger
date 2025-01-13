use std::{marker::PhantomData, sync::Arc, time::Duration};

use crate::{
    log::Log,
    log_repo::{LogEntry, LogRepo},
};

pub struct LogBook<K, R>
where
    K: Clone + Eq + std::hash::Hash + std::fmt::Debug,
    R: LogRepo<K>,
{
    repo: Arc<R>,
    _marker: PhantomData<K>,
}

impl<K, R> LogBook<K, R>
where
    K: Clone + Eq + std::hash::Hash + std::fmt::Debug,
    R: LogRepo<K>,
{
    // Constructor
    pub fn new(repo: R) -> Self {
        Self {
            repo: Arc::new(repo),
            _marker: PhantomData,
        }
    }

    // Save a new log
    pub fn save_log(&self, key: K, log: Log) -> Result<(), Box<dyn std::error::Error>> {
        self.repo.save(&key, &log)
    }

    // Update an existing log
    pub fn update_log(&self, key: K, log: Log) -> Result<(), Box<dyn std::error::Error>> {
        self.repo.update(&key, &log)
    }

    // Delete a log
    pub fn delete_log(&self, key: K) -> Result<(), Box<dyn std::error::Error>> {
        self.repo.delete_by_key(&key)
    }

    // Rename a log
    pub fn rename_log(&self, old_key: K, new_key: K) -> Result<(), Box<dyn std::error::Error>> {
        self.repo.rename(&old_key, &new_key)
    }

    // Find a log by key
    pub fn find_log(&self, key: K) -> Result<Option<LogEntry<K>>, Box<dyn std::error::Error>> {
        self.repo.find_by_key(&key)
    }

    // Find all logs
    pub fn list_logs(&self) -> Result<Vec<LogEntry<K>>, Box<dyn std::error::Error>> {
        self.repo.find_all()
    }

    // Calculate the total PIC time across all logs
    pub fn calculate_total_pic_time(&self) -> Result<Duration, Box<dyn std::error::Error>> {
        let mut total_pic_time = Duration::ZERO;

        // Iterate through all logs and sum pic_time
        for log_entry in self.list_logs()? {
            if let Some(pic_time) = log_entry.log.pic_time {
                total_pic_time += pic_time;
            }
        }

        Ok(total_pic_time)
    }
}
