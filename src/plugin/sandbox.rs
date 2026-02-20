use anyhow::{Context, Result};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub struct SandboxConfig {
    pub max_cpu_percent: u8,          // Maximum CPU usage percentage (0-100)
    pub max_memory_mb: u32,           // Maximum memory usage in MB
    pub max_execution_time: Duration, // Maximum execution time
    pub allowed_network: bool,        // Allow network access
    pub allowed_filesystem: bool,     // Allow filesystem access
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_cpu_percent: 20,
            max_memory_mb: 50,
            max_execution_time: Duration::from_secs(30),
            allowed_network: false,
            allowed_filesystem: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PluginSandbox {
    config: SandboxConfig,
    running_plugins: Arc<RwLock<Vec<RunningPlugin>>>,
}

#[derive(Debug, Clone)]
pub struct RunningPlugin {
    pub plugin_name: String,
    pub process_id: Option<u32>,
    pub start_time: std::time::Instant,
}

impl PluginSandbox {
    /// Create new plugin sandbox
    pub fn new(config: SandboxConfig) -> Self {
        Self {
            config,
            running_plugins: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Run plugin in sandbox
    pub async fn run_plugin(&self, plugin_name: &str, plugin_path: &str) -> Result<()> {
        // Create running plugin record
        let running_plugin = RunningPlugin {
            plugin_name: plugin_name.to_string(),
            process_id: None,
            start_time: std::time::Instant::now(),
        };

        // Add to running plugins
        let mut running_plugins = self.running_plugins.write().await;
        running_plugins.push(running_plugin.clone());

        // Spawn plugin process with resource limits
        #[cfg(target_os = "windows")]
        {
            // Windows implementation
            let output = Command::new("cmd")
                .args(["/c", &format!("start /B {}", plugin_path)])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to start plugin process")?;

            if !output.status.success() {
                return Err(anyhow::anyhow!("Failed to start plugin: {:?}", output));
            }
        }

        #[cfg(target_os = "linux")]
        {
            // Linux implementation with resource limits
            let output = Command::new("bash")
                .args([
                    "-c",
                    &format!(
                        "ulimit -t {} -v {} && {}",
                        self.config.max_cpu_percent,
                        self.config.max_memory_mb * 1024 * 1024,
                        plugin_path
                    ),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to start plugin process")?;

            if !output.status.success() {
                return Err(anyhow::anyhow!("Failed to start plugin: {:?}", output));
            }
        }

        #[cfg(target_os = "macos")]
        {
            // macOS implementation
            let output = Command::new("bash")
                .args(["-c", &format!("{}", plugin_path)])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to start plugin process")?;

            if !output.status.success() {
                return Err(anyhow::anyhow!("Failed to start plugin: {:?}", output));
            }
        }

        // Start monitoring the plugin
        self.monitor_plugin(plugin_name).await;

        Ok(())
    }

    /// Monitor plugin resource usage
    async fn monitor_plugin(&self, plugin_name: &str) {
        let start_time = std::time::Instant::now();

        loop {
            // Check if plugin has exceeded maximum execution time
            if start_time.elapsed() > self.config.max_execution_time {
                let _ = self.stop_plugin(plugin_name).await;
                break;
            }

            // Check resource usage
            if let Err(e) = self.check_resource_usage(plugin_name).await {
                eprintln!("Error checking resource usage: {:?}", e);
            }

            // Sleep for a short interval
            sleep(Duration::from_secs(1)).await;
        }
    }

    /// Check resource usage for plugin
    async fn check_resource_usage(&self, plugin_name: &str) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            // Windows implementation
            // Use Windows API to check resource usage
            // For simplicity, we'll just check if the process is running
            let output = Command::new("tasklist")
                .args(["/FI", &format!("IMAGENAME eq {}.exe", plugin_name)])
                .output()
                .context("Failed to check resource usage")?;

            let output_str = String::from_utf8_lossy(&output.stdout);
            if !output_str.contains(&format!("{}.exe", plugin_name)) {
                // Plugin process not running
                let mut running_plugins = self.running_plugins.write().await;
                running_plugins.retain(|p| p.plugin_name != plugin_name);
            }
        }

        #[cfg(target_os = "linux")]
        {
            // Linux implementation
            // Use ps command to check resource usage
            let output = Command::new("ps")
                .args(["aux"])
                .output()
                .context("Failed to check resource usage")?;

            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.contains(plugin_name) {
                    // Parse resource usage
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 4 {
                        // parts[2] is CPU usage, parts[3] is memory usage
                        if let Ok(cpu_usage) = parts[2].parse::<f32>() {
                            if cpu_usage > self.config.max_cpu_percent as f32 {
                                eprintln!(
                                    "Plugin {} exceeded CPU limit: {}%",
                                    plugin_name, cpu_usage
                                );
                                let _ = self.stop_plugin(plugin_name).await;
                            }
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            // macOS implementation
            // Use ps command to check resource usage
            let output = Command::new("ps")
                .args(["aux"])
                .output()
                .context("Failed to check resource usage")?;

            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.contains(plugin_name) {
                    // Parse resource usage
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 4 {
                        // parts[2] is CPU usage, parts[3] is memory usage
                        if let Ok(cpu_usage) = parts[2].parse::<f32>() {
                            if cpu_usage > self.config.max_cpu_percent as f32 {
                                eprintln!(
                                    "Plugin {} exceeded CPU limit: {}%",
                                    plugin_name, cpu_usage
                                );
                                let _ = self.stop_plugin(plugin_name).await;
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Stop plugin
    pub async fn stop_plugin(&self, plugin_name: &str) -> Result<()> {
        // Remove from running plugins
        let mut running_plugins = self.running_plugins.write().await;
        running_plugins.retain(|p| p.plugin_name != plugin_name);

        // Stop the plugin process
        #[cfg(target_os = "windows")]
        {
            // Windows implementation
            let _output = Command::new("taskkill")
                .args(["/F", "/IM", &format!("{}.exe", plugin_name)])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to stop plugin process")?;

            // Ignore error if process doesn't exist
        }

        #[cfg(target_os = "linux")]
        {
            // Linux implementation
            let output = Command::new("pkill")
                .args([&format!("^{}$", plugin_name)])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to stop plugin process")?;

            // Ignore error if process doesn't exist
        }

        #[cfg(target_os = "macos")]
        {
            // macOS implementation
            let output = Command::new("pkill")
                .args([&format!("^{}$", plugin_name)])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .context("Failed to stop plugin process")?;

            // Ignore error if process doesn't exist
        }

        Ok(())
    }

    /// Get running plugins
    pub async fn get_running_plugins(&self) -> Vec<RunningPlugin> {
        let running_plugins = self.running_plugins.read().await;
        running_plugins.clone()
    }

    /// Check if plugin is running
    pub async fn is_plugin_running(&self, plugin_name: &str) -> bool {
        let running_plugins = self.running_plugins.read().await;
        running_plugins.iter().any(|p| p.plugin_name == plugin_name)
    }
}
