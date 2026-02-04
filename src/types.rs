use chrono::{DateTime, Utc};
use thiserror::Error;

/// Événement métrique brut après parsing
#[derive(Debug, Clone)]
pub struct MetricEvent {
    pub metric_name: String,
    pub host: String,
    pub value: f64,
    pub timestamp: DateTime<Utc>,
}

/// Statistiques calculées pour une fenêtre
#[derive(Debug, Clone)]
pub struct Stats {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub sum: f64,
}

/// Types d'anomalies détectées
#[derive(Debug, Clone, PartialEq)]
pub enum AnomalyType {
    Spike,      // valeur > 2x moyenne
    Drop,       // valeur < 0.5x moyenne
    Missing,    // pas de données pendant la fenêtre
}

/// Fenêtre agrégée avec statistiques et anomalies
#[derive(Debug, Clone)]
pub struct AggregatedWindow {
    pub metric_name: String,
    pub host: String,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub stats: Stats,
    pub anomaly: Option<AnomalyType>,
}

/// Erreurs possibles lors du traitement
#[derive(Error, Debug)]
pub enum AggregationError {
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("Invalid timestamp: {0}")]
    InvalidTimestamp(String),
    
    #[error("Missing required field: {0}")]
    MissingField(String),
    
    #[error("Invalid value: {0}")]
    InvalidValue(String),
}

/// Clé unique pour identifier une fenêtre
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct WindowKey {
    pub metric_name: String,
    pub host: String,
    pub window_start: DateTime<Utc>,
}
