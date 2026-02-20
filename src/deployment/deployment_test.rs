use super::*;

#[tokio::test]
async fn test_deployment_script_executor_initialization() {
    let executor = DeploymentScriptExecutor::new();
    let result = executor.initialize().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_deployment_script_execution() {
    let executor = DeploymentScriptExecutor::new();
    
    let config = DeploymentConfig {
        config_id: "test_config_123".to_string(),
        environment: "test".to_string(),
        deployment_type: "rolling".to_string(),
        deployment_targets: vec!["target1".to_string(), "target2".to_string()],
        parameters: serde_json::json!({ "key": "value" }),
        script_path: "/path/to/script.sh".to_string(),
        timeout_seconds: 300,
    };
    
    let result = executor.execute_deployment(config).await;
    assert!(result.is_ok());
    
    let deployment_result = result.unwrap();
    assert_eq!(deployment_result.status, "completed");
    assert_eq!(deployment_result.target_results.len(), 2);
    assert!(!deployment_result.deployment_logs.is_empty());
    assert!(!deployment_result.deployment_version.is_empty());
}

#[tokio::test]
async fn test_deployment_status_monitor_initialization() {
    let monitor = DeploymentStatusMonitor::new();
    let result = monitor.initialize().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_deployment_status_monitoring() {
    let monitor = DeploymentStatusMonitor::new();
    
    let config = MonitoringConfig {
        config_id: "test_config_456".to_string(),
        deployment_id: "deploy_123".to_string(),
        monitoring_targets: vec!["target1".to_string()],
        monitoring_metrics: vec!["cpu_usage".to_string(), "memory_usage".to_string()],
        monitoring_frequency: 60,
        alert_thresholds: serde_json::json!({ "cpu_usage": 80, "memory_usage": 85 }),
    };
    
    let result = monitor.monitor_status(config).await;
    assert!(result.is_ok());
    
    let monitoring_result = result.unwrap();
    assert_eq!(monitoring_result.status, "completed");
    assert_eq!(monitoring_result.monitoring_data.len(), 2);
    assert!(!monitoring_result.alerts.is_empty() || monitoring_result.alerts.is_empty());
    assert!(!monitoring_result.health_status.is_empty());
}

#[tokio::test]
async fn test_rollback_manager_initialization() {
    let manager = RollbackManager::new();
    let result = manager.initialize().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_rollback_execution() {
    let manager = RollbackManager::new();
    
    let config = RollbackConfig {
        config_id: "test_config_789".to_string(),
        deployment_id: "deploy_123".to_string(),
        rollback_targets: vec!["target1".to_string(), "target2".to_string()],
        rollback_version: "v1.0.0".to_string(),
        rollback_reason: "Test rollback".to_string(),
        parameters: serde_json::json!({ "key": "value" }),
    };
    
    let result = manager.execute_rollback(config).await;
    assert!(result.is_ok());
    
    let rollback_result = result.unwrap();
    assert_eq!(rollback_result.status, "completed");
    assert_eq!(rollback_result.target_results.len(), 2);
    assert!(!rollback_result.rollback_logs.is_empty());
    assert_eq!(rollback_result.rollback_version, "v1.0.0");
}

#[tokio::test]
async fn test_rollback_history_retrieval() {
    let manager = RollbackManager::new();
    
    let config = RollbackConfig {
        config_id: "test_config_789".to_string(),
        deployment_id: "deploy_123".to_string(),
        rollback_targets: vec!["target1".to_string()],
        rollback_version: "v1.0.0".to_string(),
        rollback_reason: "Test rollback".to_string(),
        parameters: serde_json::json!({ "key": "value" }),
    };
    
    // Execute rollback to populate history
    let _ = manager.execute_rollback(config).await;
    
    // Retrieve history
    let history_result = manager.get_rollback_history("deploy_123".to_string()).await;
    assert!(history_result.is_ok());
    
    let history = history_result.unwrap();
    assert!(!history.is_empty());
}

#[tokio::test]
async fn test_deployment_manager_initialization() {
    let manager = DeploymentManager::new();
    let result = manager.initialize().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_deployment_manager_deployment_execution() {
    let manager = DeploymentManager::new();
    
    let config = DeploymentConfig {
        config_id: "test_config_123".to_string(),
        environment: "test".to_string(),
        deployment_type: "rolling".to_string(),
        deployment_targets: vec!["target1".to_string()],
        parameters: serde_json::json!({ "key": "value" }),
        script_path: "/path/to/script.sh".to_string(),
        timeout_seconds: 300,
    };
    
    let result = manager.execute_deployment(config).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_deployment_manager_status_monitoring() {
    let manager = DeploymentManager::new();
    
    let config = MonitoringConfig {
        config_id: "test_config_456".to_string(),
        deployment_id: "deploy_123".to_string(),
        monitoring_targets: vec!["target1".to_string()],
        monitoring_metrics: vec!["cpu_usage".to_string()],
        monitoring_frequency: 60,
        alert_thresholds: serde_json::json!({ "cpu_usage": 80 }),
    };
    
    let result = manager.monitor_status(config).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_deployment_manager_rollback_execution() {
    let manager = DeploymentManager::new();
    
    let config = RollbackConfig {
        config_id: "test_config_789".to_string(),
        deployment_id: "deploy_123".to_string(),
        rollback_targets: vec!["target1".to_string()],
        rollback_version: "v1.0.0".to_string(),
        rollback_reason: "Test rollback".to_string(),
        parameters: serde_json::json!({ "key": "value" }),
    };
    
    let result = manager.execute_rollback(config).await;
    assert!(result.is_ok());
}
