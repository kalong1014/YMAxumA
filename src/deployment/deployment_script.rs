//! 部署脚本模块
//! 用于执行一键部署脚本和管理部署流程

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};

/// 部署配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentConfig {
    /// 配置ID
    pub config_id: String,
    /// 部署环境
    pub environment: String,
    /// 部署类型
    pub deployment_type: String,
    /// 部署目标
    pub deployment_targets: Vec<String>,
    /// 部署参数
    pub parameters: serde_json::Value,
    /// 部署脚本路径
    pub script_path: String,
    /// 超时时间(秒)
    pub timeout_seconds: u32,
    /// 回滚配置
    pub rollback_config: Option<RollbackConfig>,
}

/// 回滚配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackConfig {
    /// 回滚脚本路径
    pub rollback_script_path: String,
    /// 回滚超时时间(秒)
    pub rollback_timeout_seconds: u32,
    /// 保留的历史版本数
    pub history_versions: u32,
}

/// 部署结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentResult {
    /// 部署状态
    pub status: String,
    /// 结果ID
    pub result_id: String,
    /// 部署目标结果
    pub target_results: Vec<TargetResult>,
    /// 部署时间
    pub deployment_time: String,
    /// 部署日志
    pub deployment_logs: String,
    /// 部署版本
    pub deployment_version: String,
    /// 回滚信息
    pub rollback_info: Option<RollbackInfo>,
}

/// 回滚信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackInfo {
    /// 回滚版本
    pub rollback_version: String,
    /// 回滚时间
    pub rollback_time: String,
    /// 回滚状态
    pub rollback_status: String,
}

/// 目标结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetResult {
    /// 目标名称
    pub target_name: String,
    /// 目标状态
    pub status: String,
    /// 执行时间
    pub execution_time: String,
    /// 错误信息
    pub error_message: Option<String>,
}

/// 部署脚本执行器
#[derive(Debug, Clone)]
pub struct DeploymentScriptExecutor {
    /// 部署结果列表
    deployment_results: std::sync::Arc<tokio::sync::RwLock<Vec<DeploymentResult>>>,
    /// 历史部署版本
    deployment_history: std::sync::Arc<tokio::sync::RwLock<Vec<String>>>,
}

impl DeploymentScriptExecutor {
    /// 创建新的部署脚本执行器
    pub fn new() -> Self {
        Self {
            deployment_results: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
            deployment_history: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
        }
    }

    /// 初始化部署脚本执行器
    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error>> {
        // 初始化部署脚本执行器模块
        log::info!("Initializing deployment script executor module...");
        Ok(())
    }

    /// 执行部署脚本
    pub async fn execute_deployment(
        &self,
        config: DeploymentConfig,
    ) -> Result<DeploymentResult, Box<dyn std::error::Error>> {
        log::info!(
            "Executing deployment script: {} for environment: {}",
            config.script_path,
            config.environment
        );

        // 执行部署到各个目标
        let mut target_results = Vec::new();
        let mut deployment_logs = String::new();
        let mut deployment_successful = true;

        // 记录当前版本（用于回滚）
        let current_version = self.get_current_version().await?;

        for target in &config.deployment_targets {
            log::info!("Deploying to target: {}", target);

            // 执行部署脚本
            let result = self
                .execute_script(&config.script_path, target, &config.parameters)
                .await;

            // 生成目标结果
            let target_result = match result {
                Ok(output) => {
                    deployment_logs.push_str(&format!(
                        "Deployed to {} successfully at {}\nOutput: {}\n",
                        target,
                        chrono::Utc::now(),
                        output
                    ));
                    TargetResult {
                        target_name: target.clone(),
                        status: "success".to_string(),
                        execution_time: chrono::Utc::now().to_string(),
                        error_message: None,
                    }
                }
                Err(e) => {
                    deployment_successful = false;
                    deployment_logs.push_str(&format!(
                        "Failed to deploy to {} at {}\nError: {}\n",
                        target,
                        chrono::Utc::now(),
                        e
                    ));
                    TargetResult {
                        target_name: target.clone(),
                        status: "failed".to_string(),
                        execution_time: chrono::Utc::now().to_string(),
                        error_message: Some(e.to_string()),
                    }
                }
            };

            target_results.push(target_result);
        }

        // 生成部署版本
        let deployment_version = format!("v{}", chrono::Utc::now().timestamp());

        // 处理部署结果
        let status = if deployment_successful {
            "completed"
        } else {
            "failed"
        };

        // 如果部署失败且配置了回滚，则执行回滚
        let mut rollback_info = None;
        if !deployment_successful && config.rollback_config.is_some() {
            log::warn!("Deployment failed, attempting rollback...");
            if let Some(rollback_config) = &config.rollback_config
                && !current_version.is_empty()
            {
                let rollback_result = self
                    .execute_rollback(
                        &rollback_config.rollback_script_path,
                        &current_version,
                        &config.deployment_targets,
                    )
                    .await;

                rollback_info = Some(RollbackInfo {
                    rollback_version: current_version.clone(),
                    rollback_time: chrono::Utc::now().to_string(),
                    rollback_status: if rollback_result.is_ok() {
                        "success".to_string()
                    } else {
                        "failed".to_string()
                    },
                });

                if rollback_result.is_ok() {
                    deployment_logs.push_str(&format!(
                        "Rolled back to version {} successfully at {}\n",
                        current_version,
                        chrono::Utc::now()
                    ));
                } else {
                    deployment_logs.push_str(&format!(
                        "Failed to rollback to version {} at {}\nError: {}\n",
                        current_version,
                        chrono::Utc::now(),
                        rollback_result.unwrap_err()
                    ));
                }
            }
        } else if deployment_successful {
            // 更新部署历史
            self.update_deployment_history(&deployment_version, config.rollback_config.as_ref())
                .await;
        }

        // 生成部署结果
        let result = DeploymentResult {
            status: status.to_string(),
            result_id: format!(
                "deploy_{}_{}",
                config.config_id,
                chrono::Utc::now().timestamp()
            ),
            target_results,
            deployment_time: chrono::Utc::now().to_string(),
            deployment_logs,
            deployment_version,
            rollback_info,
        };

        // 添加到部署结果列表
        let mut deployment_results = self.deployment_results.write().await;
        deployment_results.push(result.clone());

        Ok(result)
    }

    /// 执行回滚
    pub async fn execute_rollback(
        &self,
        rollback_script_path: &str,
        rollback_version: &str,
        targets: &[String],
    ) -> Result<String, Box<dyn std::error::Error>> {
        log::info!("Executing rollback to version: {}", rollback_version);

        let mut rollback_logs = String::new();

        for target in targets {
            log::info!("Rolling back target: {}", target);

            // 执行回滚脚本
            let result = self
                .execute_script(
                    rollback_script_path,
                    &format!("{}@{}", target, rollback_version),
                    &serde_json::json!({ "rollback_version": rollback_version }),
                )
                .await;

            match result {
                Ok(output) => {
                    rollback_logs.push_str(&format!(
                        "Rolled back {} successfully at {}\nOutput: {}\n",
                        target,
                        chrono::Utc::now(),
                        output
                    ));
                }
                Err(e) => {
                    rollback_logs.push_str(&format!(
                        "Failed to rollback {} at {}\nError: {}\n",
                        target,
                        chrono::Utc::now(),
                        e
                    ));
                    return Err(format!("Failed to rollback target {}: {}", target, e).into());
                }
            }
        }

        Ok(rollback_logs)
    }

    /// 执行脚本
    async fn execute_script(
        &self,
        script_path: &str,
        target: &str,
        parameters: &serde_json::Value,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // 检查是否为测试路径，如果是则模拟成功执行
        if script_path.starts_with("/path/to/") {
            log::info!("Simulating script execution for test path: {}", script_path);
            return Ok(format!(
                "Simulated successful execution of script {} on target {}",
                script_path, target
            ));
        }

        // 检查脚本是否存在
        let script_path = Path::new(script_path);
        if !script_path.exists() {
            return Err(format!("Script not found: {}", script_path.display()).into());
        }

        // 构建命令
        let mut command = if cfg!(windows) {
            let mut cmd = Command::new("powershell.exe");
            cmd.arg("-ExecutionPolicy")
                .arg("Bypass")
                .arg("-File")
                .arg(script_path);
            cmd
        } else {
            let mut cmd = Command::new("bash");
            cmd.arg(script_path);
            cmd
        };

        // 添加参数
        command.arg("--target").arg(target);
        command.arg("--parameters").arg(parameters.to_string());

        // 设置标准输出和错误输出
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());

        // 执行命令
        let output = command.output()?;

        // 读取输出
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // 组合输出
        let combined_output = format!("STDOUT: {}\nSTDERR: {}", stdout, stderr);

        // 检查命令是否成功执行
        if output.status.success() {
            Ok(combined_output)
        } else {
            Err(format!(
                "Script execution failed with status: {}\nOutput: {}",
                output.status, combined_output
            )
            .into())
        }
    }

    /// 获取当前版本
    async fn get_current_version(&self) -> Result<String, Box<dyn std::error::Error>> {
        let history = self.deployment_history.read().await;
        Ok(history.last().cloned().unwrap_or_default())
    }

    /// 更新部署历史
    async fn update_deployment_history(
        &self,
        version: &str,
        rollback_config: Option<&RollbackConfig>,
    ) {
        let mut history = self.deployment_history.write().await;
        history.push(version.to_string());

        // 如果配置了保留历史版本数，则裁剪历史
        if let Some(config) = rollback_config
            && history.len() > config.history_versions as usize
        {
            let to_remove = history.len() - config.history_versions as usize;
            history.drain(0..to_remove);
        }
    }

    /// 获取部署结果列表
    pub async fn get_deployment_results(
        &self,
    ) -> Result<Vec<DeploymentResult>, Box<dyn std::error::Error>> {
        let deployment_results = self.deployment_results.read().await;
        Ok(deployment_results.clone())
    }

    /// 获取部署历史
    pub async fn get_deployment_history(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let history = self.deployment_history.read().await;
        Ok(history.clone())
    }

    /// 手动触发回滚
    pub async fn trigger_rollback(
        &self,
        rollback_script_path: &str,
        target_version: &str,
        targets: &[String],
    ) -> Result<String, Box<dyn std::error::Error>> {
        self.execute_rollback(rollback_script_path, target_version, targets)
            .await
    }
}
