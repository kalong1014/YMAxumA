//! 插件市场模块
//! 负责插件的搜索、安装、卸载和更新

use super::{GufPlugin, GufPluginConfig};
use log::info;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 插件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    /// 插件ID
    pub id: String,
    /// 插件名称
    pub name: String,
    /// 插件版本
    pub version: String,
    /// 插件描述
    pub description: String,
    /// 插件作者
    pub author: String,
    /// 插件类型
    pub r#type: String,
    /// 插件语言
    pub language: String,
    /// 插件平台
    pub platform: Vec<String>,
    /// 插件依赖
    pub dependencies: Vec<PluginDependency>,
    /// 下载次数
    pub downloads: u64,
    /// 评分
    pub rating: f64,
    /// 最后更新时间
    pub last_updated: chrono::DateTime<chrono::Utc>,
    /// 下载链接
    pub download_url: String,
}

/// 插件依赖
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDependency {
    /// 依赖名称
    pub name: String,
    /// 依赖版本
    pub version: String,
    /// 依赖类型
    pub r#type: String,
}

/// 插件市场
#[derive(Debug, Clone)]
pub struct GufPluginMarket {
    /// 插件存储
    plugins: Arc<tokio::sync::RwLock<std::collections::HashMap<String, PluginInfo>>>,
    /// 已安装的插件
    installed_plugins: Arc<tokio::sync::RwLock<std::collections::HashMap<String, GufPlugin>>>,
    /// 市场URL
    _market_url: String,
}

impl GufPluginMarket {
    /// 创建新的插件市场
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
            installed_plugins: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
            _market_url: "https://guf-plugin-market.example.com".to_string(),
        }
    }

    /// 初始化插件市场
    pub async fn initialize(&self) -> Result<(), String> {
        info!("初始化GUF插件市场");
        // 模拟加载市场插件
        self.load_market_plugins().await
    }

    /// 加载市场插件
    async fn load_market_plugins(&self) -> Result<(), String> {
        info!("加载市场插件");

        // 模拟市场插件数据
        let market_plugins = vec![
            PluginInfo {
                id: "1".to_string(),
                name: "auth-plugin".to_string(),
                version: "1.2.0".to_string(),
                description: "认证插件，提供用户登录和权限管理功能".to_string(),
                author: "GUF Team".to_string(),
                r#type: "auth".to_string(),
                language: "rust".to_string(),
                platform: vec![
                    "windows".to_string(),
                    "linux".to_string(),
                    "macos".to_string(),
                ],
                dependencies: vec![],
                downloads: 1234,
                rating: 4.8,
                last_updated: chrono::Utc::now() - chrono::Duration::days(7),
                download_url: "https://example.com/plugins/auth-plugin-1.2.0.zip".to_string(),
            },
            PluginInfo {
                id: "2".to_string(),
                name: "analytics-plugin".to_string(),
                version: "2.0.1".to_string(),
                description: "分析插件，提供用户行为分析和数据统计功能".to_string(),
                author: "Analytics Team".to_string(),
                r#type: "analytics".to_string(),
                language: "javascript".to_string(),
                platform: vec![
                    "windows".to_string(),
                    "linux".to_string(),
                    "macos".to_string(),
                ],
                dependencies: vec![],
                downloads: 892,
                rating: 4.5,
                last_updated: chrono::Utc::now() - chrono::Duration::days(3),
                download_url: "https://example.com/plugins/analytics-plugin-2.0.1.zip".to_string(),
            },
            PluginInfo {
                id: "3".to_string(),
                name: "payment-plugin".to_string(),
                version: "1.5.3".to_string(),
                description: "支付插件，提供多种支付方式集成".to_string(),
                author: "Payment Team".to_string(),
                r#type: "payment".to_string(),
                language: "python".to_string(),
                platform: vec!["windows".to_string(), "linux".to_string()],
                dependencies: vec![],
                downloads: 567,
                rating: 4.7,
                last_updated: chrono::Utc::now() - chrono::Duration::days(14),
                download_url: "https://example.com/plugins/payment-plugin-1.5.3.zip".to_string(),
            },
        ];

        // 添加插件到市场
        let mut plugins = self.plugins.write().await;
        for plugin in market_plugins {
            plugins.insert(plugin.id.clone(), plugin);
        }

        info!("市场插件加载完成，共 {} 个插件", plugins.len());
        Ok(())
    }

    /// 搜索插件
    pub async fn search_plugins(&self, query: &str) -> Result<Vec<PluginInfo>, String> {
        info!("搜索插件: {}", query);

        let plugins = self.plugins.read().await;
        let mut results = vec![];

        for plugin in plugins.values() {
            if plugin.name.contains(query)
                || plugin.description.contains(query)
                || plugin.author.contains(query)
            {
                results.push(plugin.clone());
            }
        }

        info!("搜索完成，找到 {} 个插件", results.len());
        Ok(results)
    }

    /// 安装插件
    pub async fn install_plugin(&self, plugin_id: &str) -> Result<GufPlugin, String> {
        info!("安装插件: {}", plugin_id);

        // 检查插件是否存在
        let plugins = self.plugins.read().await;
        let plugin_info = plugins
            .get(plugin_id)
            .ok_or_else(|| format!("插件不存在: {}", plugin_id))?;

        // 检查插件是否已安装
        let installed_plugins = self.installed_plugins.read().await;
        if installed_plugins.contains_key(&plugin_info.name) {
            return Err(format!("插件已经安装: {}", plugin_info.name));
        }
        drop(installed_plugins);

        // 模拟插件下载和安装过程
        info!("下载插件: {}", plugin_info.download_url);
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // 创建插件配置
        let plugin_config = GufPluginConfig {
            name: plugin_info.name.clone(),
            version: plugin_info.version.clone(),
            description: plugin_info.description.clone(),
            author: plugin_info.author.clone(),
            r#type: plugin_info.r#type.clone(),
            language: plugin_info.language.clone(),
            platform: plugin_info.platform.clone(),
            dependencies: plugin_info
                .dependencies
                .iter()
                .map(|d| super::PluginDependency {
                    name: d.name.clone(),
                    version: d.version.clone(),
                    r#type: d.r#type.clone(),
                })
                .collect(),
            config: serde_json::json!({}),
        };

        // 创建插件
        let plugin = GufPlugin {
            config: plugin_config,
            status: super::PluginStatus::Ready,
            path: format!("plugins/{}", plugin_info.name),
            loaded_at: chrono::Utc::now(),
            started_at: None,
        };

        // 添加到已安装插件
        let mut installed_plugins = self.installed_plugins.write().await;
        installed_plugins.insert(plugin.config.name.clone(), plugin.clone());

        info!("插件安装完成: {}", plugin.config.name);
        Ok(plugin)
    }

    /// 卸载插件
    pub async fn uninstall_plugin(&self, plugin_name: &str) -> Result<(), String> {
        info!("卸载插件: {}", plugin_name);

        // 检查插件是否已安装
        let mut installed_plugins = self.installed_plugins.write().await;
        if installed_plugins.remove(plugin_name).is_none() {
            return Err(format!("插件未安装: {}", plugin_name));
        }

        // 模拟插件卸载过程
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        info!("插件卸载完成: {}", plugin_name);
        Ok(())
    }

    /// 更新插件
    pub async fn update_plugin(&self, plugin_name: &str) -> Result<GufPlugin, String> {
        info!("更新插件: {}", plugin_name);

        // 检查插件是否已安装
        let installed_plugin = {
            let installed_plugins = self.installed_plugins.read().await;
            installed_plugins
                .get(plugin_name)
                .ok_or_else(|| format!("插件未安装: {}", plugin_name))?
                .clone()
        };

        // 查找插件在市场中的信息
        let market_plugin = {
            let plugins = self.plugins.read().await;
            plugins
                .values()
                .find(|p| p.name == plugin_name)
                .ok_or_else(|| format!("插件在市场中不存在: {}", plugin_name))?
                .clone()
        };

        // 检查是否有新版本
        if market_plugin.version == installed_plugin.config.version {
            return Err(format!("插件已经是最新版本: {}", plugin_name));
        }

        // 模拟插件更新过程
        info!("下载插件更新: {}", market_plugin.download_url);
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // 创建更新后的插件配置
        let plugin_config = GufPluginConfig {
            name: market_plugin.name.clone(),
            version: market_plugin.version.clone(),
            description: market_plugin.description.clone(),
            author: market_plugin.author.clone(),
            r#type: market_plugin.r#type.clone(),
            language: market_plugin.language.clone(),
            platform: market_plugin.platform.clone(),
            dependencies: market_plugin
                .dependencies
                .iter()
                .map(|d| super::PluginDependency {
                    name: d.name.clone(),
                    version: d.version.clone(),
                    r#type: d.r#type.clone(),
                })
                .collect(),
            config: serde_json::json!({}),
        };

        // 创建更新后的插件
        let updated_plugin = GufPlugin {
            config: plugin_config,
            status: super::PluginStatus::Ready,
            path: installed_plugin.path.clone(),
            loaded_at: chrono::Utc::now(),
            started_at: None,
        };

        // 更新已安装插件
        let mut installed_plugins = self.installed_plugins.write().await;
        installed_plugins.insert(plugin_name.to_string(), updated_plugin.clone());

        info!(
            "插件更新完成: {} 版本: {}",
            plugin_name, market_plugin.version
        );
        Ok(updated_plugin)
    }

    /// 列出已安装的插件
    pub async fn list_installed_plugins(&self) -> Result<Vec<GufPlugin>, String> {
        let installed_plugins = self.installed_plugins.read().await;
        Ok(installed_plugins.values().cloned().collect())
    }

    /// 检查插件更新
    pub async fn check_for_updates(&self, plugin_name: &str) -> Result<Option<PluginInfo>, String> {
        info!("检查插件更新: {}", plugin_name);

        // 检查插件是否已安装
        let installed_plugin = {
            let installed_plugins = self.installed_plugins.read().await;
            installed_plugins
                .get(plugin_name)
                .ok_or_else(|| format!("插件未安装: {}", plugin_name))?
                .clone()
        };

        // 查找插件在市场中的信息
        let market_plugin = {
            let plugins = self.plugins.read().await;
            plugins.values().find(|p| p.name == plugin_name).cloned()
        };

        if let Some(market_plugin) = market_plugin
            && market_plugin.version != installed_plugin.config.version
        {
            return Ok(Some(market_plugin.clone()));
        }

        Ok(None)
    }

    /// 检查所有插件更新
    pub async fn check_all_updates(&self) -> Result<Vec<(String, PluginInfo)>, String> {
        info!("检查所有插件更新");

        let installed_plugins = self.installed_plugins.read().await;
        let plugins = self.plugins.read().await;
        let mut updates = vec![];

        for installed_plugin in installed_plugins.values() {
            if let Some(market_plugin) = plugins
                .values()
                .find(|p| p.name == installed_plugin.config.name)
                && market_plugin.version != installed_plugin.config.version
            {
                updates.push((installed_plugin.config.name.clone(), market_plugin.clone()));
            }
        }

        info!("检查完成，找到 {} 个插件有更新", updates.len());
        Ok(updates)
    }
}
