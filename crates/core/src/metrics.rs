use prometheus::{
    register_counter_vec, register_histogram_vec, CounterVec, HistogramVec, Registry,
};
use std::sync::OnceLock;

static REGISTRY: OnceLock<Registry> = OnceLock::new();
static JOBS_TOTAL: OnceLock<CounterVec> = OnceLock::new();
static JOB_DURATION: OnceLock<HistogramVec> = OnceLock::new();
static JOBS_FAILED: OnceLock<CounterVec> = OnceLock::new();

pub fn registry() -> &'static Registry {
    REGISTRY.get_or_init(Registry::new)
}

pub fn jobs_total() -> &'static CounterVec {
    JOBS_TOTAL.get_or_init(|| {
        register_counter_vec!("jobs_total", "Total number of jobs created", &["job_type"]).unwrap()
    })
}

pub fn job_duration() -> &'static HistogramVec {
    JOB_DURATION.get_or_init(|| {
        register_histogram_vec!(
            "job_duration_seconds",
            "Job processing duration in seconds",
            &["job_type", "status"]
        )
        .unwrap()
    })
}

pub fn jobs_failed() -> &'static CounterVec {
    JOBS_FAILED.get_or_init(|| {
        register_counter_vec!(
            "jobs_failed_total",
            "Total number of failed jobs",
            &["job_type"]
        )
        .unwrap()
    })
}
