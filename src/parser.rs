use crate::types::{AggregationError, MetricEvent};
use chrono::{DateTime, Utc};

/// Parse une ligne de métrique brute
/// Format attendu: metric=cpu_usage;host=server01;value=45.2;ts=2026-02-04T10:00:00Z
pub fn parse_metric_line(line: &str) -> Result<MetricEvent, AggregationError> {
    // Ignore les lignes vides
    if line.trim().is_empty() {
        return Err(AggregationError::ParseError("Empty line".to_string()));
    }

    // Parser les paires clé=valeur
    let mut metric_name = None;
    let mut host = None;
    let mut value = None;
    let mut timestamp = None;

    for pair in line.split(';') {
        let parts: Vec<&str> = pair.split('=').collect();
        if parts.len() != 2 {
            continue;
        }

        match parts[0].trim() {
            "metric" => metric_name = Some(parts[1].trim().to_string()),
            "host" => host = Some(parts[1].trim().to_string()),
            "value" => {
                value = parts[1].trim().parse::<f64>().ok();
            }
            "ts" => {
                timestamp = parts[1].trim().parse::<DateTime<Utc>>().ok();
            }
            _ => {}
        }
    }

    // Validation des champs requis
    let metric_name = metric_name
        .ok_or_else(|| AggregationError::MissingField("metric".to_string()))?;
    
    let host = host
        .ok_or_else(|| AggregationError::MissingField("host".to_string()))?;
    
    let value = value
        .ok_or_else(|| AggregationError::InvalidValue("value not a valid number".to_string()))?;
    
    let timestamp = timestamp
        .ok_or_else(|| AggregationError::InvalidTimestamp("invalid ISO8601 format".to_string()))?;

    // Validation de la valeur (pas NaN, pas Infinity)
    if !value.is_finite() {
        return Err(AggregationError::InvalidValue(
            "value is NaN or Infinity".to_string(),
        ));
    }

    Ok(MetricEvent {
        metric_name,
        host,
        value,
        timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_metric() {
        let line = "metric=cpu_usage;host=server01;value=45.2;ts=2026-02-04T10:00:00Z";
        let result = parse_metric_line(line);
        assert!(result.is_ok());
        
        let event = result.unwrap();
        assert_eq!(event.metric_name, "cpu_usage");
        assert_eq!(event.host, "server01");
        assert_eq!(event.value, 45.2);
    }

    #[test]
    fn test_parse_empty_line() {
        let result = parse_metric_line("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_missing_field() {
        let line = "metric=cpu_usage;value=45.2;ts=2026-02-04T10:00:00Z";
        let result = parse_metric_line(line);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_value() {
        let line = "metric=cpu_usage;host=server01;value=NaN;ts=2026-02-04T10:00:00Z";
        let result = parse_metric_line(line);
        assert!(result.is_err());
    }
}
