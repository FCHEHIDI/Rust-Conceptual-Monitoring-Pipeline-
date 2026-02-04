use crate::types::{AggregatedWindow, AnomalyType, MetricEvent, Stats, WindowKey};
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;

/// Taille de la fenêtre temporelle (30 secondes)
const WINDOW_SIZE_SECS: i64 = 30;

/// Agrégateur de métriques avec fenêtrage temporel
pub struct MetricsAggregator {
    /// Buffers actifs pour chaque fenêtre
    windows: HashMap<WindowKey, Vec<MetricEvent>>,
    /// Fenêtre courante la plus récente
    current_window_start: Option<DateTime<Utc>>,
}

impl MetricsAggregator {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            current_window_start: None,
        }
    }

    /// Calcule le début de fenêtre pour un timestamp donné
    fn calculate_window_start(timestamp: DateTime<Utc>) -> DateTime<Utc> {
        let secs = timestamp.timestamp();
        let window_start_secs = (secs / WINDOW_SIZE_SECS) * WINDOW_SIZE_SECS;
        DateTime::from_timestamp(window_start_secs, 0).unwrap()
    }

    /// Ajoute un événement métrique et retourne les fenêtres fermées
    pub fn add_event(&mut self, event: MetricEvent) -> Vec<AggregatedWindow> {
        let window_start = Self::calculate_window_start(event.timestamp);

        // Détection de nouvelle fenêtre -> fermeture des anciennes
        let closed_windows = if let Some(current) = self.current_window_start {
            if window_start > current {
                self.close_old_windows(window_start)
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // Mise à jour de la fenêtre courante
        if self.current_window_start.is_none() || window_start > self.current_window_start.unwrap() {
            self.current_window_start = Some(window_start);
        }

        // Ajouter l'événement au buffer
        let key = WindowKey {
            metric_name: event.metric_name.clone(),
            host: event.host.clone(),
            window_start,
        };

        self.windows.entry(key).or_insert_with(Vec::new).push(event);

        closed_windows
    }

    /// Ferme toutes les fenêtres antérieures à la fenêtre donnée
    fn close_old_windows(&mut self, new_window_start: DateTime<Utc>) -> Vec<AggregatedWindow> {
        let mut closed = Vec::new();

        // Trouver les clés des fenêtres à fermer
        let keys_to_close: Vec<WindowKey> = self.windows
            .keys()
            .filter(|k| k.window_start < new_window_start)
            .cloned()
            .collect();

        // Fermer chaque fenêtre et calculer les stats
        for key in keys_to_close {
            if let Some(events) = self.windows.remove(&key) {
                if let Some(aggregated) = self.aggregate_window(key, events) {
                    closed.push(aggregated);
                }
            }
        }

        closed
    }

    /// Ferme toutes les fenêtres restantes (fin du flux)
    pub fn flush(&mut self) -> Vec<AggregatedWindow> {
        let keys: Vec<WindowKey> = self.windows.keys().cloned().collect();
        let mut closed = Vec::new();

        for key in keys {
            if let Some(events) = self.windows.remove(&key) {
                if let Some(aggregated) = self.aggregate_window(key, events) {
                    closed.push(aggregated);
                }
            }
        }

        closed
    }

    /// Calcule les statistiques et détecte les anomalies pour une fenêtre
    fn aggregate_window(&self, key: WindowKey, events: Vec<MetricEvent>) -> Option<AggregatedWindow> {
        if events.is_empty() {
            return Some(AggregatedWindow {
                metric_name: key.metric_name,
                host: key.host,
                window_start: key.window_start,
                window_end: key.window_start + Duration::seconds(WINDOW_SIZE_SECS),
                stats: Stats {
                    count: 0,
                    min: 0.0,
                    max: 0.0,
                    avg: 0.0,
                    sum: 0.0,
                },
                anomaly: Some(AnomalyType::Missing),
            });
        }

        // Calcul des statistiques
        let count = events.len();
        let values: Vec<f64> = events.iter().map(|e| e.value).collect();
        
        let sum: f64 = values.iter().sum();
        let avg = sum / count as f64;
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        // Détection d'anomalies
        let mut anomaly = None;
        for &value in &values {
            if value > 2.0 * avg {
                anomaly = Some(AnomalyType::Spike);
                break;
            } else if avg > 0.0 && value < 0.5 * avg {
                anomaly = Some(AnomalyType::Drop);
                break;
            }
        }

        Some(AggregatedWindow {
            metric_name: key.metric_name,
            host: key.host,
            window_start: key.window_start,
            window_end: key.window_start + Duration::seconds(WINDOW_SIZE_SECS),
            stats: Stats {
                count,
                min,
                max,
                avg,
                sum,
            },
            anomaly,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_calculation() {
        let ts = "2026-02-04T10:00:17Z".parse::<DateTime<Utc>>().unwrap();
        let window_start = MetricsAggregator::calculate_window_start(ts);
        assert_eq!(window_start.to_rfc3339(), "2026-02-04T10:00:00+00:00");
    }

    #[test]
    fn test_add_event() {
        let mut agg = MetricsAggregator::new();
        let event = MetricEvent {
            metric_name: "cpu_usage".to_string(),
            host: "server01".to_string(),
            value: 45.2,
            timestamp: "2026-02-04T10:00:05Z".parse().unwrap(),
        };

        let closed = agg.add_event(event);
        assert_eq!(closed.len(), 0); // Aucune fenêtre fermée
    }
}
