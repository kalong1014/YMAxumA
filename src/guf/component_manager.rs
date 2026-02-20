use crate::guf::adapter::{GufComponentInfo, GufComponentStatus};
use crate::ui::core::adapter::{GufVersion, get_adapter_registry};
use async_trait::async_trait;
use futures;
use rand;
use serde_json;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 组件池配置
#[derive(Debug, Clone)]
pub struct ComponentPoolConfig {
    /// 最大组件数量
    pub max_size: usize,
    /// 最小组件数量
    pub min_size: usize,
    /// 空闲超时时间（秒）
    pub idle_timeout: u64,
    /// 组件类型
    pub component_type: String,
}

/// 组件池
pub struct ComponentPool {
    /// 组件池配置
    config: ComponentPoolConfig,
    /// 空闲组件
    idle_components: Arc<RwLock<Vec<Arc<dyn GufComponent>>>>,
    /// 活跃组件
    active_components: Arc<RwLock<std::collections::HashMap<String, Arc<dyn GufComponent>>>>,
    /// 组件工厂
    factory: Arc<dyn GufComponentFactory>,
    /// 组件配置
    component_config: serde_json::Value,
    /// 上次清理时间
    last_cleanup: std::sync::atomic::AtomicU64,
}

impl ComponentPool {
    /// 创建新的组件池
    pub fn new(
        config: ComponentPoolConfig,
        factory: Arc<dyn GufComponentFactory>,
        component_config: serde_json::Value,
    ) -> Self {
        Self {
            config,
            idle_components: Arc::new(RwLock::new(Vec::new())),
            active_components: Arc::new(RwLock::new(std::collections::HashMap::new())),
            factory,
            component_config,
            last_cleanup: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// 初始化组件池
    pub async fn initialize(&self) -> Result<(), String> {
        // 预创建最小组件数量（并行处理）
        let mut tasks = Vec::with_capacity(self.config.min_size);
        let factory = self.factory.clone();
        let component_config = self.component_config.clone();
        let component_type = self.config.component_type.clone();

        for i in 0..self.config.min_size {
            let component_id = format!("{}_{}", component_type, i);
            let factory_clone = factory.clone();
            let config_clone = component_config.clone();

            tasks.push(tokio::spawn(async move {
                let component = factory_clone.create_component(&component_id, config_clone)?;
                component.initialize().await?;
                component.start().await?;
                Ok(component)
            }));
        }

        // 收集结果并添加到空闲组件池
        let mut new_components = Vec::with_capacity(self.config.min_size);
        for task in tasks {
            match task.await {
                Ok(Ok(component)) => new_components.push(component),
                Ok(Err(e)) => return Err(e),
                Err(e) => return Err(format!("Component initialization task failed: {:?}", e)),
            }
        }

        let mut idle_components = self.idle_components.write().await;
        idle_components.extend(new_components);

        Ok(())
    }

    /// 获取组件
    pub async fn get_component(&self) -> Result<Arc<dyn GufComponent>, String> {
        // 尝试从空闲组件中获取
        let mut idle_components = self.idle_components.write().await;
        if let Some(component) = idle_components.pop() {
            // 标记为活跃
            let mut active_components = self.active_components.write().await;
            active_components.insert(component.id().to_string(), component.clone());
            return Ok(component);
        }
        drop(idle_components);

        // 检查是否达到最大组件数量
        let active_components = self.active_components.read().await;
        if active_components.len() >= self.config.max_size {
            return Err(format!(
                "Component pool reached maximum size: {}",
                self.config.max_size
            ));
        }
        drop(active_components);

        // 创建新组件
        let component_id = format!(
            "{}_{}_{}",
            self.config.component_type,
            std::process::id(),
            rand::random::<u32>()
        );
        let component = self
            .factory
            .create_component(&component_id, self.component_config.clone())?;
        component.initialize().await?;
        component.start().await?;

        // 标记为活跃
        let mut active_components = self.active_components.write().await;
        active_components.insert(component.id().to_string(), component.clone());

        Ok(component)
    }

    /// 返回组件到池
    pub async fn return_component(&self, component_id: &str) -> Result<(), String> {
        // 从活跃组件中移除
        let mut active_components = self.active_components.write().await;
        let component = match active_components.remove(component_id) {
            Some(c) => c,
            None => {
                return Err(format!(
                    "Component not found in active components: {}",
                    component_id
                ));
            }
        };
        drop(active_components);

        // 检查组件状态
        if component.status() != GufComponentStatus::Started {
            // 组件状态异常，销毁并创建新组件
            component.stop().await.ok();
            component.destroy().await.ok();
            return Ok(());
        }

        // 检查空闲组件数量
        let mut idle_components = self.idle_components.write().await;
        if idle_components.len() >= self.config.max_size {
            // 超出最大数量，销毁组件
            component.stop().await.ok();
            component.destroy().await.ok();
            return Ok(());
        }

        // 返回空闲组件池
        idle_components.push(component);

        Ok(())
    }

    /// 清理空闲组件
    pub async fn cleanup(&self) -> Result<(), String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 检查是否需要清理
        let last_cleanup = self.last_cleanup.load(std::sync::atomic::Ordering::Relaxed);
        if now - last_cleanup < 60 {
            // 每分钟清理一次
            return Ok(());
        }

        // 更新最后清理时间
        self.last_cleanup
            .store(now, std::sync::atomic::Ordering::Relaxed);

        // 清理超时空闲组件
        let mut idle_components = self.idle_components.write().await;
        let mut components_to_clean = Vec::new();

        // 标记需要移除的组件
        while idle_components.len() > self.config.min_size {
            if let Some(component) = idle_components.pop() {
                components_to_clean.push(component);
            }
        }
        drop(idle_components);

        // 并行清理组件
        let mut tasks = Vec::with_capacity(components_to_clean.len());
        for component in components_to_clean {
            tasks.push(tokio::spawn(async move {
                component.stop().await.ok();
                component.destroy().await.ok();
            }));
        }

        // 等待所有清理任务完成
        for task in tasks {
            let _ = task.await;
        }

        Ok(())
    }

    /// 获取池状态
    pub async fn get_status(&self) -> (usize, usize) {
        let idle = self.idle_components.read().await.len();
        let active = self.active_components.read().await.len();
        (idle, active)
    }

    /// 关闭组件池
    pub async fn shutdown(&self) -> Result<(), String> {
        // 清理空闲组件
        let mut idle_components = self.idle_components.write().await;
        for component in idle_components.drain(..) {
            component.stop().await.ok();
            component.destroy().await.ok();
        }
        drop(idle_components);

        // 清理活跃组件
        let mut active_components = self.active_components.write().await;
        for component in active_components.values() {
            component.stop().await.ok();
            component.destroy().await.ok();
        }
        active_components.clear();

        Ok(())
    }
}

/// 组件池映射
pub type ComponentPoolMap = std::collections::HashMap<String, Arc<ComponentPool>>;

/// GUF 组件管理器
/// 负责管理 GUF 组件的生命周期和状态
pub struct GufComponentManager {
    /// 组件注册表
    component_registry: Arc<RwLock<GufComponentRegistry>>,
    /// 组件实例映射
    component_instances: Arc<RwLock<ComponentInstanceMap>>,
    /// 组件依赖图
    dependency_graph: Arc<RwLock<DependencyGraph>>,
    /// 组件池映射
    component_pools: Arc<RwLock<ComponentPoolMap>>,
    /// 初始化状态
    initialized: bool,
}

/// 组件实例映射
pub type ComponentInstanceMap = std::collections::HashMap<String, Arc<dyn GufComponent>>;

/// 依赖图
pub type DependencyGraph = std::collections::HashMap<String, Vec<String>>;

/// GUF 组件注册表
pub struct GufComponentRegistry {
    /// 已注册组件
    components: Vec<GufComponentInfo>,
}

impl GufComponentRegistry {
    /// 创建新的组件注册表
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
        }
    }

    /// 注册组件
    pub fn register(&mut self, component_info: GufComponentInfo) {
        self.components.push(component_info);
    }

    /// 注销组件
    pub fn unregister(&mut self, component_id: &str) {
        self.components.retain(|c| c.id != component_id);
    }

    /// 获取组件
    pub fn get(&self, component_id: &str) -> Option<&GufComponentInfo> {
        self.components.iter().find(|c| c.id == component_id)
    }

    /// 更新组件状态
    pub fn update_status(&mut self, component_id: &str, status: GufComponentStatus) {
        if let Some(component) = self.components.iter_mut().find(|c| c.id == component_id) {
            component.status = status;
        }
    }
}

/// GUF 组件 trait
#[async_trait]
pub trait GufComponent: Send + Sync {
    /// 获取组件 ID
    fn id(&self) -> &str;

    /// 获取组件名称
    fn name(&self) -> &str;

    /// 获取组件版本
    fn version(&self) -> &str;

    /// 获取组件状态
    fn status(&self) -> GufComponentStatus;

    /// 初始化组件
    async fn initialize(&self) -> Result<(), String>;

    /// 启动组件
    async fn start(&self) -> Result<(), String>;

    /// 停止组件
    async fn stop(&self) -> Result<(), String>;

    /// 销毁组件
    async fn destroy(&self) -> Result<(), String>;

    /// 获取组件依赖
    fn get_dependencies(&self) -> Vec<String>;
}

/// GUF 组件工厂
pub trait GufComponentFactory: Send + Sync {
    /// 创建组件实例
    fn create_component(
        &self,
        component_id: &str,
        config: serde_json::Value,
    ) -> Result<Arc<dyn GufComponent>, String>;
}

impl GufComponentManager {
    /// 创建新的组件管理器
    pub fn new() -> Self {
        // 创建默认的组件注册表
        let component_registry = Arc::new(RwLock::new(GufComponentRegistry::new()));
        Self {
            component_registry,
            component_instances: Arc::new(RwLock::new(ComponentInstanceMap::new())),
            dependency_graph: Arc::new(RwLock::new(DependencyGraph::new())),
            component_pools: Arc::new(RwLock::new(ComponentPoolMap::new())),
            initialized: false,
        }
    }

    /// 使用指定的组件注册表创建新的组件管理器
    pub fn new_with_registry(component_registry: Arc<RwLock<GufComponentRegistry>>) -> Self {
        Self {
            component_registry,
            component_instances: Arc::new(RwLock::new(ComponentInstanceMap::new())),
            dependency_graph: Arc::new(RwLock::new(DependencyGraph::new())),
            component_pools: Arc::new(RwLock::new(ComponentPoolMap::new())),
            initialized: false,
        }
    }

    /// 创建组件池
    pub async fn create_component_pool(
        &self,
        pool_id: &str,
        config: ComponentPoolConfig,
        factory: Arc<dyn GufComponentFactory>,
        component_config: serde_json::Value,
    ) -> Result<(), String> {
        let pool = Arc::new(ComponentPool::new(config, factory, component_config));
        pool.initialize().await?;

        let mut pools = self.component_pools.write().await;
        pools.insert(pool_id.to_string(), pool);

        Ok(())
    }

    /// 从组件池获取组件
    pub async fn get_component_from_pool(
        &self,
        pool_id: &str,
    ) -> Result<Arc<dyn GufComponent>, String> {
        let pools = self.component_pools.read().await;
        let pool = pools
            .get(pool_id)
            .ok_or_else(|| format!("Component pool not found: {}", pool_id))?;

        let component = pool.get_component().await?;
        Ok(component)
    }

    /// 返回组件到组件池
    pub async fn return_component_to_pool(
        &self,
        pool_id: &str,
        component_id: &str,
    ) -> Result<(), String> {
        let pools = self.component_pools.read().await;
        let pool = pools
            .get(pool_id)
            .ok_or_else(|| format!("Component pool not found: {}", pool_id))?;

        pool.return_component(component_id).await
    }

    /// 清理组件池
    pub async fn cleanup_component_pools(&self) -> Result<(), String> {
        let pools = self.component_pools.read().await;
        for pool in pools.values() {
            pool.cleanup().await?;
        }

        Ok(())
    }

    /// 获取组件池状态
    pub async fn get_component_pool_status(&self, pool_id: &str) -> Result<(usize, usize), String> {
        let pools = self.component_pools.read().await;
        let pool = pools
            .get(pool_id)
            .ok_or_else(|| format!("Component pool not found: {}", pool_id))?;

        Ok(pool.get_status().await)
    }

    /// 关闭组件池
    pub async fn shutdown_component_pool(&self, pool_id: &str) -> Result<(), String> {
        let mut pools = self.component_pools.write().await;
        if let Some(pool) = pools.remove(pool_id) {
            pool.shutdown().await
        } else {
            Err(format!("Component pool not found: {}", pool_id))
        }
    }

    /// 关闭所有组件池
    pub async fn shutdown_all_component_pools(&self) -> Result<(), String> {
        let mut pools = self.component_pools.write().await;
        for pool in pools.values() {
            pool.shutdown().await?;
        }
        pools.clear();

        Ok(())
    }
}

impl Clone for GufComponentManager {
    fn clone(&self) -> Self {
        Self {
            component_registry: self.component_registry.clone(),
            component_instances: self.component_instances.clone(),
            dependency_graph: self.dependency_graph.clone(),
            component_pools: self.component_pools.clone(),
            initialized: self.initialized,
        }
    }
}

impl GufComponentManager {
    /// 初始化组件管理器
    pub async fn init(&mut self) -> Result<(), String> {
        // 初始化组件管理器
        // 这里可以添加初始化逻辑
        self.initialized = true;
        Ok(())
    }

    /// 检查是否已初始化
    pub fn is_initialized(&self) -> bool {
        // 简单检查，实际应用中可能需要更复杂的逻辑
        self.initialized
    }

    /// 注册组件
    pub async fn register_component(&self, component_info: GufComponentInfo) -> Result<(), String> {
        let mut registry = self.component_registry.write().await;
        registry.register(component_info);
        Ok(())
    }

    /// 注销组件
    pub async fn unregister_component(&self, component_id: &str) -> Result<(), String> {
        // 停止并销毁组件
        self.destroy_component(component_id).await?;

        // 从注册表中移除
        let mut registry = self.component_registry.write().await;
        registry.unregister(component_id);

        // 从依赖图中移除
        let mut dependency_graph = self.dependency_graph.write().await;
        dependency_graph.remove(component_id);

        Ok(())
    }

    /// 创建组件
    pub async fn create_component(
        &self,
        factory: &dyn GufComponentFactory,
        component_id: &str,
        config: serde_json::Value,
    ) -> Result<Arc<dyn GufComponent>, String> {
        // 验证参数
        if component_id.is_empty() {
            return Err("Component ID cannot be empty".to_string());
        }

        // 检查组件是否已存在
        let instances = self.component_instances.read().await;
        if instances.contains_key(component_id) {
            return Err(format!("Component already exists: {}", component_id));
        }
        drop(instances);

        // 创建组件实例
        let component = factory
            .create_component(component_id, config)
            .map_err(|e| format!("Failed to create component: {}", e))?;

        // 注册到实例映射
        let mut instances = self.component_instances.write().await;
        instances.insert(component_id.to_string(), component.clone());

        // 更新依赖图
        let dependencies = component.get_dependencies();

        // 检查依赖循环
        if self
            .check_dependency_cycle(component_id, &dependencies)
            .await
        {
            instances.remove(component_id);
            return Err(format!(
                "Dependency cycle detected for component: {}",
                component_id
            ));
        }

        let mut dependency_graph = self.dependency_graph.write().await;
        dependency_graph.insert(component_id.to_string(), dependencies);

        // 更新组件状态
        let mut registry = self.component_registry.write().await;
        registry.update_status(component_id, GufComponentStatus::Registered);

        Ok(component)
    }

    /// 检查依赖循环
    async fn check_dependency_cycle(&self, component_id: &str, dependencies: &[String]) -> bool {
        // 检查直接循环依赖
        for dep_id in dependencies {
            if dep_id == component_id {
                return true;
            }
        }

        // 检查简单的依赖链
        let dependency_graph = self.dependency_graph.read().await;

        // 检查是否存在 A -> B -> A 这样的循环
        for dep_id in dependencies {
            if let Some(dep_deps) = dependency_graph.get(dep_id) {
                for dep_dep_id in dep_deps {
                    if dep_dep_id == component_id {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// 创建 Godot 组件
    pub async fn create_godot_component(
        &self,
        component_type: &str,
        props: serde_json::Value,
    ) -> Result<Arc<dyn GufComponent>, String> {
        // 验证参数
        if component_type.is_empty() {
            return Err("Component type cannot be empty".to_string());
        }

        // 使用 Godot UI Framework v4.4 版本
        let godot_version = GufVersion {
            major: 4,
            minor: 4,
            patch: 0,
        };

        // 获取适配器注册表
        let registry = get_adapter_registry().await;

        // 获取适用于 v4.4 的适配器
        let adapter = registry
            .get_adapter(&godot_version)
            .ok_or_else(|| "No adapter found for Godot UI Framework v4.4".to_string())?;

        // 创建 Godot 组件
        let component_result = adapter.create_component(component_type, props).await;
        let component_data =
            component_result.map_err(|e| format!("Failed to create Godot component: {:?}", e))?;

        // 提取组件 ID
        let component_id = component_data
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Failed to get component ID".to_string())?
            .to_string();

        // 检查组件是否已存在
        let instances = self.component_instances.read().await;
        if instances.contains_key(&component_id) {
            return Err(format!("Godot component already exists: {}", component_id));
        }
        drop(instances);

        // 创建 GufComponent 包装器
        let godot_component = GodotComponent::new(
            component_id.clone(),
            component_type.to_string(),
            "4.4.0".to_string(),
            component_data,
            adapter.clone(),
        );

        // 注册到实例映射
        let mut instances = self.component_instances.write().await;
        instances.insert(component_id.clone(), Arc::new(godot_component));

        // 更新组件状态
        let mut registry = self.component_registry.write().await;
        registry.update_status(&component_id, GufComponentStatus::Registered);

        // 返回创建的组件
        instances
            .get(&component_id)
            .ok_or_else(|| "Failed to retrieve created component".to_string())
            .cloned()
    }

    /// 初始化组件
    pub async fn initialize_component(&self, component_id: &str) -> Result<(), String> {
        // 验证参数
        if component_id.is_empty() {
            return Err("Component ID cannot be empty".to_string());
        }

        // 检查组件是否存在
        let component = {
            let instances = self.component_instances.read().await;
            instances
                .get(component_id)
                .ok_or_else(|| format!("Component {} not found", component_id))?
                .clone()
        };

        // 检查组件当前状态
        let current_status = {
            let registry = self.component_registry.read().await;
            registry.get(component_id).map(|c| c.status.clone())
        };

        if let Some(status) = current_status {
            match status {
                GufComponentStatus::Started => {
                    return Err(format!("Component {} is already started", component_id));
                }
                GufComponentStatus::Initializing => {
                    return Err(format!(
                        "Component {} is already initializing",
                        component_id
                    ));
                }
                _ => {}
            }
        }

        // 更新组件状态
        {
            let mut registry = self.component_registry.write().await;
            registry.update_status(component_id, GufComponentStatus::Initializing);
        }

        // 初始化组件
        match component.initialize().await {
            Ok(_) => {
                // 更新组件状态
                let mut registry = self.component_registry.write().await;
                registry.update_status(component_id, GufComponentStatus::Started);
                Ok(())
            }
            Err(e) => {
                // 更新组件状态为错误
                let mut registry = self.component_registry.write().await;
                registry.update_status(component_id, GufComponentStatus::Error(e.clone()));
                Err(format!(
                    "Failed to initialize component {}: {}",
                    component_id, e
                ))
            }
        }
    }

    /// 启动组件
    pub fn start_component(
        &self,
        component_id: &str,
    ) -> futures::future::BoxFuture<'_, Result<(), String>> {
        let self_clone = self.clone();
        let component_id = component_id.to_string();

        Box::pin(async move {
            // 验证参数
            if component_id.is_empty() {
                return Err("Component ID cannot be empty".to_string());
            }

            // 检查组件是否存在
            let component = {
                let instances = self_clone.component_instances.read().await;
                instances
                    .get(&component_id)
                    .ok_or_else(|| format!("Component {} not found", component_id))?
                    .clone()
            };

            // 检查组件当前状态
            let current_status = {
                let registry = self_clone.component_registry.read().await;
                registry.get(&component_id).map(|c| c.status.clone())
            };

            if let Some(status) = current_status {
                match status {
                    GufComponentStatus::Started => {
                        return Err(format!("Component {} is already started", component_id));
                    }
                    GufComponentStatus::Error(_) => {
                        return Err(format!("Component {} is in error state", component_id));
                    }
                    _ => {}
                }
            }

            // 启动依赖组件
            {
                let dependency_graph = self_clone.dependency_graph.read().await;
                if let Some(dependencies) = dependency_graph.get(&component_id) {
                    for dep_id in dependencies {
                        if let Err(e) = self_clone.start_component(dep_id).await {
                            return Err(format!("Failed to start dependency {}: {}", dep_id, e));
                        }
                    }
                }
            }

            // 启动组件
            match component.start().await {
                Ok(_) => {
                    // 更新组件状态
                    let mut registry = self_clone.component_registry.write().await;
                    registry.update_status(&component_id, GufComponentStatus::Started);
                    Ok(())
                }
                Err(e) => {
                    // 更新组件状态为错误
                    let mut registry = self_clone.component_registry.write().await;
                    registry.update_status(&component_id, GufComponentStatus::Error(e.clone()));
                    Err(format!("Failed to start component {}: {}", component_id, e))
                }
            }
        })
    }

    /// 停止组件
    pub async fn stop_component(&self, component_id: &str) -> Result<(), String> {
        // 验证参数
        if component_id.is_empty() {
            return Err("Component ID cannot be empty".to_string());
        }

        // 检查组件是否存在
        let component = {
            let instances = self.component_instances.read().await;
            instances
                .get(component_id)
                .ok_or_else(|| format!("Component {} not found", component_id))?
                .clone()
        };

        // 检查组件当前状态
        let current_status = {
            let registry = self.component_registry.read().await;
            registry.get(component_id).map(|c| c.status.clone())
        };

        if let Some(status) = current_status {
            if status == GufComponentStatus::Stopped {
                return Err(format!("Component {} is already stopped", component_id));
            }
        }

        // 停止组件
        match component.stop().await {
            Ok(_) => {
                // 更新组件状态
                let mut registry = self.component_registry.write().await;
                registry.update_status(component_id, GufComponentStatus::Stopped);
                Ok(())
            }
            Err(e) => {
                // 更新组件状态为错误
                let mut registry = self.component_registry.write().await;
                registry.update_status(component_id, GufComponentStatus::Error(e.clone()));
                Err(format!("Failed to stop component {}: {}", component_id, e))
            }
        }
    }

    /// 销毁组件
    pub async fn destroy_component(&self, component_id: &str) -> Result<(), String> {
        // 验证参数
        if component_id.is_empty() {
            return Err("Component ID cannot be empty".to_string());
        }

        // 检查组件是否存在
        let instances = self.component_instances.read().await;
        if !instances.contains_key(component_id) {
            return Err(format!("Component {} not found", component_id));
        }
        drop(instances);

        // 停止组件
        if let Err(e) = self.stop_component(component_id).await {
            log::warn!("Failed to stop component before destruction: {}", e);
        }

        // 销毁组件
        let component = {
            let instances = self.component_instances.read().await;
            instances.get(component_id).cloned()
        };

        if let Some(component) = component
            && let Err(e) = component.destroy().await
        {
            log::warn!("Failed to destroy component: {}", e);
        }

        // 从实例映射中移除
        let mut instances = self.component_instances.write().await;
        instances.remove(component_id);

        // 从依赖图中移除
        let mut dependency_graph = self.dependency_graph.write().await;
        dependency_graph.remove(component_id);

        // 从所有其他组件的依赖中移除
        for (_, dependencies) in dependency_graph.iter_mut() {
            dependencies.retain(|dep| dep != component_id);
        }

        // 更新组件状态
        let mut registry = self.component_registry.write().await;
        registry.update_status(component_id, GufComponentStatus::Stopped);

        Ok(())
    }

    /// 获取组件
    pub async fn get_component(&self, component_id: &str) -> Option<Arc<dyn GufComponent>> {
        let instances = self.component_instances.read().await;
        instances.get(component_id).cloned()
    }

    /// 获取所有组件
    pub async fn get_all_components(&self) -> Vec<Arc<dyn GufComponent>> {
        let instances = self.component_instances.read().await;
        instances.values().cloned().collect()
    }

    /// 批量获取组件（减少锁竞争）
    pub async fn get_components_batch(
        &self,
        component_ids: &[&str],
    ) -> std::collections::HashMap<String, Arc<dyn GufComponent>> {
        let instances = self.component_instances.read().await;
        let mut result = std::collections::HashMap::with_capacity(component_ids.len());

        for id in component_ids {
            if let Some(component) = instances.get(*id) {
                result.insert(id.to_string(), component.clone());
            }
        }

        result
    }

    /// 批量启动组件（并行处理）
    pub async fn start_components_batch(
        &self,
        component_ids: &[&str],
    ) -> Result<Vec<String>, String> {
        let mut errors = Vec::new();

        // 并行处理
        let tasks: Vec<_> = component_ids
            .iter()
            .map(|id| {
                let self_clone = self.clone();
                let id = id.to_string();

                tokio::spawn(async move {
                    let result = self_clone.start_component(&id).await;
                    (id, result)
                })
            })
            .collect();

        // 收集结果
        for task in tasks {
            if let Ok((id, result)) = task.await
                && let Err(e) = result
            {
                errors.push(format!("Component {}: {}", id, e));
            }
        }

        if !errors.is_empty() {
            Err(errors.join("; "))
        } else {
            Ok(component_ids.iter().map(|s| s.to_string()).collect())
        }
    }

    /// 获取组件状态
    pub async fn get_component_status(&self, component_id: &str) -> Option<GufComponentStatus> {
        let registry = self.component_registry.read().await;
        registry.get(component_id).map(|c| c.status.clone())
    }

    /// 检查组件是否健康
    pub async fn check_component_health(&self, component_id: &str) -> Result<bool, String> {
        let instances = self.component_instances.read().await;
        let component = instances
            .get(component_id)
            .ok_or_else(|| format!("Component {} not found", component_id))?;

        // 检查组件状态
        match component.status() {
            GufComponentStatus::Started => Ok(true),
            GufComponentStatus::Error(_) => Ok(false),
            _ => Ok(false),
        }
    }

    /// 启动所有组件
    pub async fn start_all_components(&self) -> Result<(), String> {
        let instances = self.component_instances.read().await;
        let component_ids: Vec<String> = instances.keys().cloned().collect();
        drop(instances);

        for component_id in component_ids {
            if let Err(e) = self.start_component(&component_id).await {
                eprintln!("Failed to start component {}: {}", component_id, e);
            }
        }

        Ok(())
    }

    /// 停止所有组件
    pub async fn stop_all_components(&self) -> Result<(), String> {
        let instances = self.component_instances.read().await;
        let component_ids: Vec<String> = instances.keys().cloned().collect();
        drop(instances);

        for component_id in component_ids {
            if let Err(e) = self.stop_component(&component_id).await {
                eprintln!("Failed to stop component {}: {}", component_id, e);
            }
        }

        Ok(())
    }
}

/// Godot 组件实现
/// 包装 Godot UI Framework v4.4 的组件实例
pub struct GodotComponent {
    id: String,
    name: String,
    version: String,
    status: GufComponentStatus,
    component_data: serde_json::Value,
    adapter: Arc<dyn crate::ui::core::adapter::GufAdapter>,
    dependencies: Vec<String>,
}

impl GodotComponent {
    pub fn new(
        id: String,
        name: String,
        version: String,
        component_data: serde_json::Value,
        adapter: Arc<dyn crate::ui::core::adapter::GufAdapter>,
    ) -> Self {
        Self {
            id,
            name,
            version,
            status: GufComponentStatus::Registered,
            component_data,
            adapter,
            dependencies: Vec::new(),
        }
    }

    /// 获取组件数据
    pub fn component_data(&self) -> &serde_json::Value {
        &self.component_data
    }
}

#[async_trait]
impl GufComponent for GodotComponent {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn status(&self) -> GufComponentStatus {
        self.status.clone()
    }

    async fn initialize(&self) -> Result<(), String> {
        // Godot 组件初始化
        Ok(())
    }

    async fn start(&self) -> Result<(), String> {
        // Godot 组件启动
        Ok(())
    }

    async fn stop(&self) -> Result<(), String> {
        // Godot 组件停止
        Ok(())
    }

    async fn destroy(&self) -> Result<(), String> {
        // 销毁 Godot 组件
        self.adapter
            .destroy_component(&self.id)
            .await
            .map_err(|e| format!("Failed to destroy Godot component: {:?}", e))
    }

    fn get_dependencies(&self) -> Vec<String> {
        self.dependencies.clone()
    }
}

/// 示例组件实现
pub struct ExampleComponent {
    id: String,
    name: String,
    version: String,
    status: GufComponentStatus,
    dependencies: Vec<String>,
}

impl ExampleComponent {
    pub fn new(id: String, name: String, version: String, dependencies: Vec<String>) -> Self {
        Self {
            id,
            name,
            version,
            status: GufComponentStatus::Registered,
            dependencies,
        }
    }
}

#[async_trait]
impl GufComponent for ExampleComponent {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn status(&self) -> GufComponentStatus {
        self.status.clone()
    }

    async fn initialize(&self) -> Result<(), String> {
        Ok(())
    }

    async fn start(&self) -> Result<(), String> {
        Ok(())
    }

    async fn stop(&self) -> Result<(), String> {
        Ok(())
    }

    async fn destroy(&self) -> Result<(), String> {
        Ok(())
    }

    fn get_dependencies(&self) -> Vec<String> {
        self.dependencies.clone()
    }
}

/// GUF 组件管理器错误
#[derive(Debug, thiserror::Error)]
pub enum GufComponentManagerError {
    #[error("Component not found: {0}")]
    ComponentNotFound(String),

    #[error("Component initialization failed: {0}")]
    InitializationFailed(String),

    #[error("Component start failed: {0}")]
    StartFailed(String),

    #[error("Component stop failed: {0}")]
    StopFailed(String),

    #[error("Component destroy failed: {0}")]
    DestroyFailed(String),

    #[error("Dependency error: {0}")]
    DependencyError(String),
}
