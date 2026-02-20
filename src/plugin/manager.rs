use super::cross_language::{CrossLanguageRuntime, PluginLanguage};
use super::format::PluginManifest;
use super::sign::{PluginSigner, SignatureInfo};
use super::version_manager::PluginVersionManager;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub name: String,
    pub version: String,
    pub status: PluginStatus,
    pub manifest: Option<PluginManifest>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PluginStatus {
    Installed,
    Enabled,
    Disabled,
    Uninstalled,
}

#[derive(Debug, Clone)]
pub struct PluginManager {
    plugins: Arc<RwLock<HashMap<String, PluginInfo>>>,
    permission_manager: Arc<PluginPermissionManager>,
    version_manager: Arc<PluginVersionManager>,
    cross_language_runtime: Arc<CrossLanguageRuntime>,
}

impl PluginManager {
    pub fn new() -> Result<Self> {
        let plugins_dir = Path::new("..").join("plugins");

        std::fs::create_dir_all(&plugins_dir).context(format!(
            "Failed to create plugins directory: {:?}",
            plugins_dir
        ))?;

        let version_manager = Arc::new(PluginVersionManager::new(&plugins_dir));
        let cross_language_runtime = Arc::new(CrossLanguageRuntime::new()?);

        Ok(Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
            permission_manager: Arc::new(PluginPermissionManager::new()),
            version_manager,
            cross_language_runtime,
        })
    }

    pub async fn install_plugin(&self, plugin_path: &str) -> Result<PluginInfo> {
        let path = Path::new(plugin_path);

        // 验证插件签名
        self.verify_plugin_signature(path)?;

        // 检测插件语言
        let language = self.cross_language_runtime.detect_language(path);

        // 初始化语言运行时
        self.cross_language_runtime
            .initialize_runtime(language.clone())
            .await?;

        // 启动跨语言插件
        if language != PluginLanguage::Rust {
            self.cross_language_runtime.start_plugin(path).await?;
        }

        // 模拟插件安装逻辑
        let plugin_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");

        let plugin_info = PluginInfo {
            name: plugin_name.to_string(),
            version: "1.0.0".to_string(),
            status: PluginStatus::Installed,
            manifest: None,
        };

        let mut plugins = self.plugins.write().await;
        plugins.insert(plugin_name.to_string(), plugin_info.clone());

        // 注册插件权限配置
        self.permission_manager.register_plugin(plugin_name).await;

        Ok(plugin_info)
    }

    /// 验证插件签名
    fn verify_plugin_signature(&self, plugin_path: &Path) -> Result<()> {
        // 检查签名文件是否存在
        let signature_path = plugin_path.with_extension("signature.json");
        if !signature_path.exists() {
            return Err(anyhow::anyhow!("签名文件不存在: {:?}", signature_path));
        }

        // 加载签名信息
        let signature_content = fs::read_to_string(&signature_path)
            .context(format!("读取签名文件失败: {:?}", signature_path))?;
        let signature_info: SignatureInfo =
            serde_json::from_str(&signature_content).context("解析签名信息失败")?;

        // 验证签名
        let mut signer = PluginSigner::new();
        // 加载默认公钥（实际项目中应该从配置或内置存储中加载）
        signer
            .load_public_key("data/plugins/public_key.pem")
            .map_err(|e| anyhow::anyhow!("加载公钥失败: {}", e))?;

        let verified = signer
            .verify_signature(plugin_path, &signature_info)
            .map_err(|e| anyhow::anyhow!("验证签名失败: {}", e))?;

        if !verified {
            return Err(anyhow::anyhow!("签名验证失败，插件可能被篡改"));
        }

        Ok(())
    }

    pub async fn enable_plugin(&self, plugin_name: &str) -> Result<()> {
        let mut plugins = self.plugins.write().await;
        if let Some(plugin) = plugins.get_mut(plugin_name) {
            plugin.status = PluginStatus::Enabled;
        }
        Ok(())
    }

    pub async fn disable_plugin(&self, plugin_name: &str) -> Result<()> {
        let mut plugins = self.plugins.write().await;
        if let Some(plugin) = plugins.get_mut(plugin_name) {
            plugin.status = PluginStatus::Disabled;
        }
        Ok(())
    }

    pub async fn uninstall_plugin(&self, plugin_name: &str) -> Result<()> {
        let mut plugins = self.plugins.write().await;
        plugins.remove(plugin_name);

        // 移除插件权限配置
        self.permission_manager.remove_plugin(plugin_name).await;

        Ok(())
    }

    pub async fn update_plugin(&self, plugin_name: &str) -> Result<()> {
        let plugins = self.plugins.read().await;
        let current_version = if let Some(plugin) = plugins.get(plugin_name) {
            plugin.version.clone()
        } else {
            return Err(anyhow::anyhow!("插件 {} 不存在", plugin_name));
        };
        drop(plugins);

        // 检查更新
        if let Some(update_info) = self
            .version_manager
            .check_update(plugin_name, &current_version)
            .await
        {
            // 执行更新
            self.version_manager
                .update_plugin(plugin_name, &update_info.version)
                .await
                .map_err(|e| anyhow::anyhow!("更新插件失败: {}", e))?;

            // 更新插件信息
            let mut plugins = self.plugins.write().await;
            if let Some(plugin) = plugins.get_mut(plugin_name) {
                plugin.version = update_info.version;
            }

            Ok(())
        } else {
            Err(anyhow::anyhow!("没有可用的更新版本"))
        }
    }

    /// 检查插件更新
    ///
    /// # 参数
    /// * `plugin_name` - 插件名称
    ///
    /// # 返回
    /// * `Result<Option<super::version_manager::PluginVersionInfo>, anyhow::Error>` - 可用的更新版本信息
    pub async fn check_plugin_update(
        &self,
        plugin_name: &str,
    ) -> Result<Option<super::version_manager::PluginVersionInfo>> {
        let plugins = self.plugins.read().await;
        let current_version = if let Some(plugin) = plugins.get(plugin_name) {
            plugin.version.clone()
        } else {
            return Err(anyhow::anyhow!("插件 {} 不存在", plugin_name));
        };
        drop(plugins);

        Ok(self
            .version_manager
            .check_update(plugin_name, &current_version)
            .await)
    }

    /// 获取所有插件的更新状态
    ///
    /// # 返回
    /// * `std::collections::HashMap<String, Option<super::version_manager::PluginVersionInfo>>` - 插件更新状态
    pub async fn get_all_update_status(
        &self,
    ) -> std::collections::HashMap<String, Option<super::version_manager::PluginVersionInfo>> {
        self.version_manager.get_all_update_status().await
    }

    /// 获取版本管理器
    ///
    /// # 返回
    /// * `Arc<PluginVersionManager>` - 版本管理器
    pub fn get_version_manager(&self) -> Arc<PluginVersionManager> {
        self.version_manager.clone()
    }

    pub async fn get_all_plugins(&self) -> Vec<PluginInfo> {
        let plugins = self.plugins.read().await;
        plugins.values().cloned().collect()
    }

    pub async fn get_plugins_by_status(&self, status: PluginStatus) -> Vec<PluginInfo> {
        let plugins = self.plugins.read().await;
        plugins
            .values()
            .filter(|p| p.status == status)
            .cloned()
            .collect()
    }

    /// 授予插件权限
    pub async fn grant_permission(
        &self,
        plugin_name: &str,
        permission: super::permission::PluginPermission,
    ) {
        self.permission_manager
            .grant_permission(plugin_name, permission)
            .await;
    }

    /// 拒绝插件权限
    pub async fn deny_permission(
        &self,
        plugin_name: &str,
        permission: super::permission::PluginPermission,
    ) {
        self.permission_manager
            .deny_permission(plugin_name, permission)
            .await;
    }

    /// 检查插件是否有指定权限
    pub async fn check_permission(
        &self,
        plugin_name: &str,
        permission: &super::permission::PluginPermission,
    ) -> bool {
        self.permission_manager
            .check_permission(plugin_name, permission)
            .await
    }

    /// 获取插件的所有有效权限
    pub async fn get_effective_permissions(
        &self,
        plugin_name: &str,
    ) -> std::collections::HashSet<super::permission::PluginPermission> {
        self.permission_manager
            .get_effective_permissions(plugin_name)
            .await
    }

    /// 重置插件权限
    pub async fn reset_permissions(&self, plugin_name: &str) {
        self.permission_manager.reset_permissions(plugin_name).await;
    }

    /// 获取权限管理器
    pub fn get_permission_manager(&self) -> Arc<super::permission::PluginPermissionManager> {
        self.permission_manager.clone()
    }

    /// 调用跨语言插件方法
    pub async fn call_cross_language_method(
        &self,
        plugin_name: &str,
        method_name: &str,
        params: serde_json::Value,
        language: PluginLanguage,
    ) -> Result<serde_json::Value> {
        self.cross_language_runtime
            .call_method(plugin_name, method_name, params, language)
            .await
    }

    /// 订阅跨语言插件事件
    pub async fn subscribe_cross_language_event(
        &self,
        plugin_name: &str,
        event_name: &str,
        callback: Box<dyn Fn(serde_json::Value) + Send + Sync>,
        language: PluginLanguage,
    ) -> Result<()> {
        self.cross_language_runtime
            .subscribe_event(plugin_name, event_name, callback, language)
            .await
    }

    /// 获取跨语言运行时
    pub fn get_cross_language_runtime(&self) -> Arc<CrossLanguageRuntime> {
        self.cross_language_runtime.clone()
    }

    /// 获取插件的语言类型
    pub fn get_plugin_language(&self, plugin_path: &Path) -> PluginLanguage {
        self.cross_language_runtime.detect_language(plugin_path)
    }
}

// 为了方便使用，重新导出权限相关的类型
pub use super::permission::{
    PluginPermission, PluginPermissionChecker, PluginPermissionConfig, PluginPermissionManager,
};
