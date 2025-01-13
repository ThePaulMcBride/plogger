use std::error::Error;

use crate::log::Log;

pub trait LogRepo<K>
where
    K: Clone + Eq + std::fmt::Debug,
{
    fn save(&self, key: &K, log: &Log) -> Result<(), Box<dyn Error>>;
    fn update(&self, key: &K, log: &Log) -> Result<(), Box<dyn Error>>;
    fn find_by_key(&self, key: &K) -> Result<Option<LogEntry<K>>, Box<dyn Error>>;
    fn find_all(&self) -> Result<Vec<LogEntry<K>>, Box<dyn Error>>;
    fn delete_by_key(&self, key: &K) -> Result<(), Box<dyn Error>>;
    fn rename(&self, old_key: &K, new_key: &K) -> Result<(), Box<dyn Error>>;
}

#[derive(Debug)]
pub struct LogEntry<K> {
    pub key: K,
    pub log: Log,
}
