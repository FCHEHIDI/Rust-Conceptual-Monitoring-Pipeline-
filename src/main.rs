mod types;
mod parser;
mod aggregator;

use aggregator::MetricsAggregator;
use parser::parse_metric_line;
use std::io::{self, BufRead};

fn main() {
    println!("🚀 Metrics Aggregator - Real-time monitoring pipeline");
    println!("📥 Reading metrics from stdin...\n");

    let mut aggregator = MetricsAggregator::new();
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        match line {
            Ok(line) => {
                // Parser la ligne
                match parse_metric_line(&line) {
                    Ok(event) => {
                        // Ajouter l'événement à l'agrégateur
                        let closed_windows = aggregator.add_event(event);
                        
                        // Afficher les fenêtres fermées
                        for window in closed_windows {
                            print_aggregated_window(&window);
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Parse error: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("❌ IO error: {}", e);
                break;
            }
        }
    }

    // Flush des fenêtres restantes
    println!("\n📊 Flushing remaining windows...");
    let remaining = aggregator.flush();
    for window in remaining {
        print_aggregated_window(&window);
    }

    println!("\n✅ Processing complete!");
}

fn print_aggregated_window(window: &types::AggregatedWindow) {
    println!("┌─────────────────────────────────────────────────────────");
    println!("│ 📈 AGGREGATED WINDOW");
    println!("├─────────────────────────────────────────────────────────");
    println!("│ Metric:  {}", window.metric_name);
    println!("│ Host:    {}", window.host);
    println!("│ Window:  {} → {}", 
        window.window_start.format("%H:%M:%S"),
        window.window_end.format("%H:%M:%S")
    );
    println!("├─────────────────────────────────────────────────────────");
    println!("│ STATISTICS:");
    println!("│   Count: {}", window.stats.count);
    println!("│   Min:   {:.2}", window.stats.min);
    println!("│   Max:   {:.2}", window.stats.max);
    println!("│   Avg:   {:.2}", window.stats.avg);
    println!("│   Sum:   {:.2}", window.stats.sum);
    
    if let Some(anomaly) = &window.anomaly {
        println!("├─────────────────────────────────────────────────────────");
        println!("│ ⚠️  ANOMALY DETECTED: {:?}", anomaly);
    }
    
    println!("└─────────────────────────────────────────────────────────\n");
}
