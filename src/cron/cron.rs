//! Cron service implementation

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use anyhow::{Result, Context};

/// Cron schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronSchedule {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expr: Option<String>,
}

/// Cron job state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJobState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_run_at_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_at_ms: Option<i64>,
    pub run_count: i32,
}

impl Default for CronJobState {
    fn default() -> Self {
        Self {
            last_run_at_ms: None,
            next_run_at_ms: None,
            run_count: 0,
        }
    }
}

/// Cron job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJob {
    pub id: String,
    pub name: String,
    pub schedule: CronSchedule,
    pub message: String,
    pub enabled: bool,
    pub deliver: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    pub state: CronJobState,
    pub created_at: DateTime<Utc>,
}

impl CronJob {
    /// Create a new cron job
    pub fn new(name: &str, schedule: CronSchedule, message: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            schedule,
            message: message.to_string(),
            enabled: true,
            deliver: false,
            channel: None,
            to: None,
            state: CronJobState::default(),
            created_at: Utc::now(),
        }
    }
}

/// Cron service
pub struct CronService {
    store_path: PathBuf,
    jobs: Arc<RwLock<HashMap<String, CronJob>>>,
    on_job: Option<Arc<dyn Fn(&CronJob) -> Result<String> + Send + Sync>>,
}

impl CronService {
    pub fn new(store_path: PathBuf, _on_job: Option<Arc<dyn Fn(&CronJob) -> Result<String> + Send + Sync>>) -> Self {
        let jobs = Arc::new(RwLock::new(HashMap::new()));
        
        // Load existing jobs
        let service = Self {
            store_path,
            jobs,
            on_job: None,
        };
        
        if let Ok(loaded_jobs) = service.load_jobs() {
            let mut jobs = service.jobs.blocking_write();
            for job in loaded_jobs {
                jobs.insert(job.id.clone(), job);
            }
        }
        
        service
    }
    
    /// Set the job handler
    pub fn set_on_job(&mut self, handler: Arc<dyn Fn(&CronJob) -> Result<String> + Send + Sync>) {
        self.on_job = Some(handler);
    }
    
    /// Add a new job
    pub fn add_job(
        &self,
        name: &str,
        schedule: CronSchedule,
        message: &str,
        deliver: bool,
        channel: Option<&str>,
        to: Option<&str>,
    ) -> Result<CronJob> {
        let mut job = CronJob::new(name, schedule, message);
        job.deliver = deliver;
        job.channel = channel.map(|s| s.to_string());
        job.to = to.map(|s| s.to_string());
        
        // Calculate next run time
        job.state.next_run_at_ms = self.calculate_next_run(&job.schedule);
        
        let mut jobs = self.jobs.blocking_write();
        jobs.insert(job.id.clone(), job.clone());
        
        self.save_jobs()?;
        
        Ok(job)
    }
    
    /// Remove a job
    pub fn remove_job(&self, job_id: &str) -> bool {
        let mut jobs = self.jobs.blocking_write();
        let removed = jobs.remove(job_id).is_some();
        
        if removed {
            let _ = self.save_jobs();
        }
        
        removed
    }
    
    /// Enable or disable a job
    pub fn enable_job(&self, job_id: &str, enabled: bool) -> Option<CronJob> {
        let mut jobs = self.jobs.blocking_write();
        if let Some(job) = jobs.get_mut(job_id) {
            job.enabled = enabled;
            let job = job.clone();
            let _ = self.save_jobs();
            Some(job)
        } else {
            None
        }
    }
    
    /// List all jobs
    pub fn list_jobs(&self, include_disabled: bool) -> Vec<CronJob> {
        let jobs = self.jobs.blocking_read();
        jobs.values()
            .filter(|job| include_disabled || job.enabled)
            .cloned()
            .collect()
    }
    
    /// Start the cron service
    pub fn start(&self) -> Result<()> {
        // Placeholder for cron service start
        Ok(())
    }
    
    /// Stop the cron service
    pub fn stop(&self) {
        // Placeholder for cron service stop
    }
    
    /// Calculate next run time
    fn calculate_next_run(&self, schedule: &CronSchedule) -> Option<i64> {
        let now = chrono::Utc::now().timestamp_millis();
        
        match schedule.kind.as_str() {
            "every" => {
                let every_ms = schedule.every_ms?;
                Some(now + every_ms)
            }
            "cron" => {
                // Simplified: just add 1 hour for now
                Some(now + 3600 * 1000)
            }
            _ => None,
        }
    }
    
    /// Load jobs from storage
    fn load_jobs(&self) -> Result<Vec<CronJob>> {
        if !self.store_path.exists() {
            return Ok(Vec::new());
        }
        
        let content = std::fs::read_to_string(&self.store_path)
            .context("Failed to read cron store")?;
        
        let jobs: Vec<CronJob> = serde_json::from_str(&content)
            .context("Failed to parse cron store")?;
        
        Ok(jobs)
    }
    
    /// Save jobs to storage
    fn save_jobs(&self) -> Result<()> {
        if let Some(parent) = self.store_path.parent() {
            std::fs::create_dir_all(parent)
                .context("Failed to create cron directory")?;
        }
        
        let jobs = self.jobs.blocking_read();
        let jobs: Vec<&CronJob> = jobs.values().collect();
        
        let content = serde_json::to_string_pretty(&jobs)
            .context("Failed to serialize jobs")?;
        
        std::fs::write(&self.store_path, content)
            .context("Failed to write cron store")?;
        
        Ok(())
    }
}
