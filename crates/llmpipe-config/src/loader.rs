use std::path::Path;

use anyhow::{anyhow, Context, Result};
use regex::Regex;

use crate::schema::{PipelineConfig, SinkBackend, StepConfig};

/// Load and validate a pipeline config from a YAML file.
/// Environment variables in the form `${VAR}` are interpolated.
pub fn load_config(path: &Path) -> Result<PipelineConfig> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read config file: {}", path.display()))?;

    let interpolated = interpolate_env_vars(&raw)?;

    let config: PipelineConfig = serde_saphyr::from_str(&interpolated)
        .with_context(|| "failed to parse YAML config")?;

    validate_config(&config)?;

    Ok(config)
}

fn interpolate_env_vars(input: &str) -> Result<String> {
    // Match ${VAR_NAME} patterns
    let re = Regex::new(r"\$\{([A-Za-z_][A-Za-z0-9_]*)\}").unwrap();
    let mut result = String::with_capacity(input.len());
    let mut last_end = 0;

    for cap in re.captures_iter(input) {
        let full_match = cap.get(0).unwrap();
        let var_name = &cap[1];

        result.push_str(&input[last_end..full_match.start()]);

        let value = std::env::var(var_name)
            .with_context(|| format!("environment variable '{}' not set", var_name))?;
        result.push_str(&value);

        last_end = full_match.end();
    }
    result.push_str(&input[last_end..]);
    Ok(result)
}

fn validate_config(cfg: &PipelineConfig) -> Result<()> {
    if cfg.pipeline.id.trim().is_empty() {
        return Err(anyhow!("pipeline.id must not be empty"));
    }

    if cfg.steps.is_empty() {
        return Err(anyhow!("pipeline must have at least one step"));
    }

    // Check embedder comes before any sink
    let mut seen_embedder = false;
    for step in &cfg.steps {
        match step {
            StepConfig::Embedder(_) => seen_embedder = true,
            StepConfig::Sink(s) => {
                if s.backend != SinkBackend::Console && !seen_embedder {
                    return Err(anyhow!(
                        "sink step '{}' must come after an embedder step (or use console backend)",
                        s.name
                    ));
                }
            }
            _ => {}
        }
    }

    Ok(())
}
