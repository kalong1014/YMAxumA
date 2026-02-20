//! 部署自动化模块
//! 用于一键部署脚本、部署状态监控和部署回滚机制

pub mod deployment_script;
pub mod rollback_mechanism;
pub mod status_monitoring;

/// 部署自动化管理器
#[derive(Debug, Clone)]
pub struct DeploymentManager {
    deployment_script: deployment_script::DeploymentScriptExecutor,
    status_monitoring: status_monitoring::DeploymentStatusMonitor,
    rollback_mechanism: rollback_mechanism::RollbackManager,
}

impl DeploymentManager {
    /// 创建新的部署自动化管理器
    pub fn new() -> Self {
        Self {
            deployment_script: deployment_script::DeploymentScriptExecutor::new(),
            status_monitoring: status_monitoring::DeploymentStatusMonitor::new(),
            rollback_mechanism: rollback_mechanism::RollbackManager::new(),
        }
    }

    /// 初始化部署自动化
    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.deployment_script.initialize().await?;
        self.status_monitoring.initialize().await?;
        self.rollback_mechanism.initialize().await?;
        Ok(())
    }

    /// 执行部署脚本
    pub async fn execute_deployment(
        &self,
        config: deployment_script::DeploymentConfig,
    ) -> Result<deployment_script::DeploymentResult, Box<dyn std::error::Error>> {
        self.deployment_script.execute_deployment(config).await
    }

    /// 监控部署状态
    pub async fn monitor_status(
        &self,
        config: status_monitoring::MonitoringConfig,
    ) -> Result<status_monitoring::MonitoringResult, Box<dyn std::error::Error>> {
        self.status_monitoring.monitor_status(config).await
    }

    /// 执行部署回滚
    pub async fn execute_rollback(
        &self,
        config: rollback_mechanism::RollbackConfig,
    ) -> Result<rollback_mechanism::RollbackResult, Box<dyn std::error::Error>> {
        self.rollback_mechanism.execute_rollback(config).await
    }
}
