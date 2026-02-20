//! 插件加载器模块
//! 负责加载不同语言和平台的GUF插件

use super::{GufPlugin, GufPluginConfig, PluginStatus};
use log::info;
use std::sync::Arc;

/// 插件加载器
#[derive(Debug, Clone)]
pub struct GufPluginLoader {
    /// 插件管理器引用
    plugin_manager: Arc<super::plugin_manager::GufPluginManager>,
}

impl GufPluginLoader {
    /// 创建新的插件加载器
    pub fn new() -> Self {
        Self {
            plugin_manager: Arc::new(super::plugin_manager::GufPluginManager::new()),
        }
    }

    /// 初始化插件加载器
    pub async fn initialize(&self) -> Result<(), String> {
        info!("初始化GUF插件加载器");
        // 初始化插件管理器
        self.plugin_manager.initialize().await
    }

    /// 加载插件
    pub async fn load_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载插件: {}", plugin_path);

        // 检查插件文件是否存在
        if !std::path::Path::new(plugin_path).exists() {
            return Err(format!("插件文件不存在: {}", plugin_path));
        }

        // 解析插件配置
        let plugin_config = self.parse_plugin_config(plugin_path).await?;

        // 创建插件
        let plugin = GufPlugin {
            config: plugin_config,
            status: PluginStatus::Initializing,
            path: plugin_path.to_string(),
            loaded_at: chrono::Utc::now(),
            started_at: None,
        };

        // 添加插件到管理器
        self.plugin_manager.add_plugin(plugin.clone()).await?;

        // 模拟插件加载过程
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        // 更新插件状态
        let mut updated_plugin = plugin;
        updated_plugin.status = PluginStatus::Ready;

        info!("插件加载完成: {}", updated_plugin.config.name);
        Ok(updated_plugin)
    }

    /// 解析插件配置
    async fn parse_plugin_config(&self, plugin_path: &str) -> Result<GufPluginConfig, String> {
        info!("解析插件配置: {}", plugin_path);

        // 这里应该根据插件类型和格式解析配置
        // 为了演示，返回一个示例配置
        Ok(GufPluginConfig {
            name: "example-plugin".to_string(),
            version: "1.0.0".to_string(),
            description: "示例插件".to_string(),
            author: "GUF Team".to_string(),
            r#type: "example".to_string(),
            language: "rust".to_string(),
            platform: vec![
                "windows".to_string(),
                "linux".to_string(),
                "macos".to_string(),
            ],
            dependencies: vec![],
            config: serde_json::json!({
                "key": "value",
                "enabled": true
            }),
        })
    }

    /// 加载Rust插件
    pub async fn load_rust_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载Rust插件: {}", plugin_path);
        // 这里应该实现Rust插件的加载逻辑
        self.load_plugin(plugin_path).await
    }

    /// 加载Python插件
    pub async fn load_python_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载Python插件: {}", plugin_path);
        // 这里应该实现Python插件的加载逻辑
        self.load_plugin(plugin_path).await
    }

    /// 加载JavaScript插件
    pub async fn load_javascript_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载JavaScript插件: {}", plugin_path);
        // 这里应该实现JavaScript插件的加载逻辑
        self.load_plugin(plugin_path).await
    }

    /// 加载Java插件
    pub async fn load_java_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载Java插件: {}", plugin_path);
        // 这里应该实现Java插件的加载逻辑
        self.load_plugin(plugin_path).await
    }

    /// 加载C#插件
    pub async fn load_csharp_plugin(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("加载C#插件: {}", plugin_path);
        // 这里应该实现C#插件的加载逻辑
        self.load_plugin(plugin_path).await
    }

    /// 根据文件扩展名加载插件
    pub async fn load_plugin_by_extension(&self, plugin_path: &str) -> Result<GufPlugin, String> {
        info!("根据文件扩展名加载插件: {}", plugin_path);

        let extension = std::path::Path::new(plugin_path)
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| format!("无法获取文件扩展名: {}", plugin_path))?;

        match extension.to_lowercase().as_str() {
            "rs" => self.load_rust_plugin(plugin_path).await,
            "py" => self.load_python_plugin(plugin_path).await,
            "js" | "jsx" | "ts" | "tsx" => self.load_javascript_plugin(plugin_path).await,
            "java" => self.load_java_plugin(plugin_path).await,
            "cs" => self.load_csharp_plugin(plugin_path).await,
            _ => Err(format!("不支持的插件文件类型: {}", extension)),
        }
    }

    /// 卸载插件
    pub async fn unload_plugin(&self, plugin_name: &str) -> Result<(), String> {
        info!("卸载插件: {}", plugin_name);
        self.plugin_manager.unload_plugin(plugin_name).await
    }

    /// 列出已加载的插件
    pub async fn list_loaded_plugins(&self) -> Result<Vec<GufPlugin>, String> {
        self.plugin_manager.list_plugins().await
    }

    /// 检查插件是否已加载
    pub async fn is_plugin_loaded(&self, plugin_name: &str) -> bool {
        self.plugin_manager.plugin_exists(plugin_name).await
    }

    /// 获取已加载插件的数量
    pub async fn get_loaded_plugin_count(&self) -> usize {
        self.plugin_manager.get_plugin_count().await
    }
}
