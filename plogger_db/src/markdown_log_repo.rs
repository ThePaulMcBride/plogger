use std::{error::Error, fs, io::Write, path::PathBuf};

use crate::{
    log::Log,
    log_repo::{LogEntry, LogRepo},
};

#[derive(Debug)]
pub struct FileLogRepository {
    directory: PathBuf,
}

impl FileLogRepository {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

impl LogRepo<String> for FileLogRepository {
    fn save(&self, key: &String, log: &Log) -> Result<(), Box<dyn Error>> {
        let file_path = self.directory.join(key);

        // Serialize log to YAML
        let yaml_content = serde_yaml::to_string(log)?;

        // Create front matter format
        let formatted_content = format!(
            "---\n{}\n---\n{}",
            yaml_content,
            log.remarks.clone().unwrap_or_default()
        );

        // Write to file
        let mut file = fs::File::create(file_path)?;
        file.write_all(formatted_content.as_bytes())?;

        Ok(())
    }

    fn update(&self, key: &String, log: &Log) -> Result<(), Box<dyn Error>> {
        let file_path = self.directory.join(key);
        if !file_path.exists() {
            return Err("Log file not found for update.".into());
        }
        self.save(key, log)
    }
    fn find_by_key(&self, key: &String) -> Result<Option<LogEntry<String>>, Box<dyn Error>> {
        let file_path = self.directory.join(key);
        if file_path.exists() {
            let content = fs::read_to_string(file_path)?;
            let parts: Vec<&str> = content.splitn(3, "---").collect();
            if parts.len() == 3 {
                let yaml_content = parts[1];
                let log: Log = serde_yaml::from_str(yaml_content)?;
                Ok(Some(LogEntry {
                    key: key.clone(),
                    log,
                }))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    fn find_all(&self) -> Result<Vec<LogEntry<String>>, Box<dyn Error>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(&self.directory)? {
            let entry = entry?;
            let key = entry.file_name().into_string().unwrap_or_default();
            let content = fs::read_to_string(entry.path())?;
            let parts: Vec<&str> = content.splitn(3, "---").collect();
            if parts.len() == 3 {
                let yaml_content = parts[1];
                let log: Log = serde_yaml::from_str(yaml_content)?;
                entries.push(LogEntry { key, log });
            }
        }

        entries.sort_by(|a, b| a.log.date.cmp(&b.log.date));

        Ok(entries)
    }

    fn delete_by_key(&self, key: &String) -> Result<(), Box<dyn Error>> {
        let file_path = self.directory.join(key);
        if file_path.exists() {
            fs::remove_file(file_path)?;
        }
        Ok(())
    }

    fn rename(&self, old_key: &String, new_key: &String) -> Result<(), Box<dyn Error>> {
        let old_path = self.directory.join(old_key);
        let new_path = self.directory.join(new_key);
        if old_path.exists() {
            fs::rename(old_path, new_path)?;
            Ok(())
        } else {
            Err("Log file not found for renaming.".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use time::{macros::date, Duration};
    use uuid::Uuid;

    use super::*;
    use std::fs;

    // Helper function to create a unique temporary directory for each test
    fn unique_temp_dir() -> PathBuf {
        let test_dir = std::env::temp_dir().join(format!("log_repo_test_{}", Uuid::new_v4()));
        fs::create_dir_all(&test_dir).expect("Failed to create temp test directory");
        test_dir
    }

    // Helper function to clean up the test directory
    fn cleanup_dir(path: &std::path::Path) {
        fs::remove_dir_all(path).expect("Failed to clean up test directory");
    }

    #[test]
    fn test_save_and_find_log() {
        let test_dir = unique_temp_dir();
        let repo = FileLogRepository::new(test_dir.clone());

        let log = Log {
            date: date!(2025 - 01 - 01),
            aircraft_type: "Boeing 747".to_string(),
            aircraft_identifier: "N12345".to_string(),
            departure_airport: "JFK".to_string(),
            arrival_airport: "LAX".to_string(),
            pic_time: Some(Duration::new(3600, 0)),   // 1 hour
            picus_time: Some(Duration::new(1200, 0)), // 20 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight".to_string()),
        };

        let key = "log1".to_string();
        repo.save(&key, &log).expect("Failed to save log");

        let found_log = repo.find_by_key(&key).expect("Failed to find log");
        assert!(found_log.is_some());
        let found_log = found_log.unwrap();
        assert_eq!(found_log.key, key);
        assert_eq!(found_log.log.aircraft_type, "Boeing 747");

        cleanup_dir(&test_dir)
    }

    #[test]
    fn test_update_log() {
        let test_dir = unique_temp_dir();
        let repo = FileLogRepository::new(test_dir.clone());

        let log = Log {
            date: date!(2022 - 02 - 11),
            aircraft_type: "Boeing 747".to_string(),
            aircraft_identifier: "N12345".to_string(),
            departure_airport: "JFK".to_string(),
            arrival_airport: "LAX".to_string(),
            pic_time: Some(Duration::new(3600, 0)),   // 1 hour
            picus_time: Some(Duration::new(1200, 0)), // 20 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight".to_string()),
        };

        let key = "log1".to_string();
        repo.save(&key, &log).expect("Failed to save log");

        let updated_log = Log {
            remarks: Some("Updated remarks".to_string()),
            ..log // Keep the other fields the same
        };

        repo.update(&key, &updated_log)
            .expect("Failed to update log");

        let found_log = repo.find_by_key(&key).expect("Failed to find updated log");
        assert!(found_log.is_some());
        let found_log = found_log.unwrap();
        assert_eq!(found_log.key, key);
        assert_eq!(found_log.log.remarks, Some("Updated remarks".to_string()));

        cleanup_dir(&test_dir)
    }

    #[test]
    fn test_delete_log() {
        let test_dir = unique_temp_dir();
        let repo = FileLogRepository::new(test_dir.clone());

        let log = Log {
            date: date!(2009 - 11 - 9),
            aircraft_type: "Boeing 747".to_string(),
            aircraft_identifier: "N12345".to_string(),
            departure_airport: "JFK".to_string(),
            arrival_airport: "LAX".to_string(),
            pic_time: Some(Duration::new(3600, 0)),   // 1 hour
            picus_time: Some(Duration::new(1200, 0)), // 20 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight".to_string()),
        };

        let key = "log1".to_string();
        repo.save(&key, &log).expect("Failed to save log");

        repo.delete_by_key(&key).expect("Failed to delete log");

        let found_log = repo.find_by_key(&key).expect("Failed to find deleted log");
        assert!(found_log.is_none());

        cleanup_dir(&test_dir)
    }

    #[test]
    fn test_rename_log() {
        let test_dir = unique_temp_dir();
        let repo = FileLogRepository::new(test_dir.clone());

        let log = Log {
            date: date!(2009 - 11 - 9),
            aircraft_type: "Boeing 747".to_string(),
            aircraft_identifier: "N12345".to_string(),
            departure_airport: "JFK".to_string(),
            arrival_airport: "LAX".to_string(),
            pic_time: Some(Duration::new(3600, 0)),   // 1 hour
            picus_time: Some(Duration::new(1200, 0)), // 20 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight".to_string()),
        };

        let old_key = "log1".to_string();
        let new_key = "log_renamed".to_string();
        repo.save(&old_key, &log).expect("Failed to save log");

        repo.rename(&old_key, &new_key)
            .expect("Failed to rename log");

        let found_log = repo
            .find_by_key(&new_key)
            .expect("Failed to find renamed log");
        assert!(found_log.is_some());
        let found_log = found_log.unwrap();
        assert_eq!(found_log.key, new_key);

        cleanup_dir(&test_dir)
    }

    #[test]
    fn test_find_all_logs() {
        let test_dir = unique_temp_dir();
        let repo = FileLogRepository::new(test_dir.clone());

        let log1 = Log {
            date: date!(2025 - 01 - 01),
            aircraft_type: "Boeing 747".to_string(),
            aircraft_identifier: "N12345".to_string(),
            departure_airport: "JFK".to_string(),
            arrival_airport: "LAX".to_string(),
            pic_time: Some(Duration::new(3600, 0)),   // 1 hour
            picus_time: Some(Duration::new(1200, 0)), // 20 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight 1".to_string()),
        };

        let log2 = Log {
            date: date!(2025 - 01 - 02),
            aircraft_type: "Airbus A320".to_string(),
            aircraft_identifier: "N67890".to_string(),
            departure_airport: "SFO".to_string(),
            arrival_airport: "ORD".to_string(),
            pic_time: Some(Duration::new(7200, 0)), // 2 hours
            picus_time: Some(Duration::new(1500, 0)), // 25 minutes
            night_time: None,
            cross_country_time: None,
            simulated_instrument_time: None,
            actual_instrument_time: None,
            remarks: Some("Test flight 2".to_string()),
        };

        repo.save(&"log1".to_string(), &log1)
            .expect("Failed to save log1");
        repo.save(&"log2".to_string(), &log2)
            .expect("Failed to save log2");

        let all_logs = repo.find_all().expect("Failed to find all logs");

        assert_eq!(all_logs.len(), 2);
        assert_eq!(all_logs[0].key, "log1".to_string());
        assert_eq!(all_logs[1].key, "log2".to_string());

        cleanup_dir(&test_dir)
    }
}
