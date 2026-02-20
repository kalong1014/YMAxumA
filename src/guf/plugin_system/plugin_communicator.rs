//! 插件通信器模块
//! 负责插件间的通信和事件处理

use chrono;
use log::info;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid;

/// 插件消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMessage {
    /// 消息ID
    pub id: String,
    /// 发送插件
    pub from: String,
    /// 接收插件
    pub to: String,
    /// 消息类型
    pub r#type: String,
    /// 消息数据
    pub data: serde_json::Value,
    /// 消息时间
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// 插件事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEvent {
    /// 事件ID
    pub id: String,
    /// 事件名称
    pub name: String,
    /// 发送插件
    pub from: String,
    /// 事件数据
    pub data: serde_json::Value,
    /// 事件时间
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// 事件回调类型
pub type EventCallback = Arc<dyn Fn(serde_json::Value) + Send + Sync>;

/// 插件通信器
#[derive(Clone)]
pub struct GufPluginCommunicator {
    /// 消息通道
    message_channels: Arc<
        tokio::sync::RwLock<
            std::collections::HashMap<String, tokio::sync::mpsc::Sender<PluginMessage>>,
        >,
    >,
    /// 事件订阅
    event_subscriptions: Arc<
        tokio::sync::RwLock<
            std::collections::HashMap<
                String,
                std::collections::HashMap<String, Vec<EventCallback>>,
            >,
        >,
    >,
    /// 消息历史
    message_history: Arc<tokio::sync::RwLock<std::collections::VecDeque<PluginMessage>>>,
}

impl GufPluginCommunicator {
    /// 创建新的插件通信器
    pub fn new() -> Self {
        Self {
            message_channels: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
            event_subscriptions: Arc::new(tokio::sync::RwLock::new(
                std::collections::HashMap::new(),
            )),
            message_history: Arc::new(tokio::sync::RwLock::new(
                std::collections::VecDeque::with_capacity(1000),
            )),
        }
    }

    /// 初始化插件通信器
    pub async fn initialize(&self) -> Result<(), String> {
        info!("初始化GUF插件通信器");
        Ok(())
    }

    /// 注册消息通道
    pub async fn register_message_channel(
        &self,
        plugin_name: &str,
    ) -> Result<tokio::sync::mpsc::Receiver<PluginMessage>, String> {
        info!("注册消息通道: {}", plugin_name);

        let (sender, receiver) = tokio::sync::mpsc::channel(100);

        let mut message_channels = self.message_channels.write().await;
        message_channels.insert(plugin_name.to_string(), sender);

        Ok(receiver)
    }

    /// 发送消息
    pub async fn send_message(
        &self,
        from_plugin: &str,
        to_plugin: &str,
        message: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        info!("发送消息从 {} 到 {}", from_plugin, to_plugin);

        // 检查目标插件是否存在
        let message_channels = self.message_channels.read().await;
        let sender = message_channels
            .get(to_plugin)
            .ok_or_else(|| format!("目标插件不存在: {}", to_plugin))?;

        // 创建消息
        let plugin_message = PluginMessage {
            id: uuid::Uuid::new_v4().to_string(),
            from: from_plugin.to_string(),
            to: to_plugin.to_string(),
            r#type: "request".to_string(),
            data: message,
            timestamp: chrono::Utc::now(),
        };

        // 发送消息
        sender
            .send(plugin_message.clone())
            .await
            .map_err(|e| format!("消息发送失败: {}", e))?;

        // 记录消息历史
        let mut message_history = self.message_history.write().await;
        message_history.push_back(plugin_message.clone());
        if message_history.len() > 1000 {
            message_history.pop_front();
        }

        info!("消息发送成功: {}", plugin_message.id);
        Ok(serde_json::json!({
            "message_id": plugin_message.id,
            "status": "success",
            "timestamp": plugin_message.timestamp
        }))
    }

    /// 发布事件
    pub async fn publish_event(
        &self,
        plugin_name: &str,
        event: &str,
        data: serde_json::Value,
    ) -> Result<(), String> {
        info!("发布事件: {} 来自 {}", event, plugin_name);

        // 创建事件
        let plugin_event = PluginEvent {
            id: uuid::Uuid::new_v4().to_string(),
            name: event.to_string(),
            from: plugin_name.to_string(),
            data: data.clone(),
            timestamp: chrono::Utc::now(),
        };

        // 通知所有订阅者
        let event_subscriptions = self.event_subscriptions.read().await;
        if let Some(subscribers) = event_subscriptions.get(event) {
            for (subscriber_name, callbacks) in subscribers {
                info!("通知订阅者: {} 事件: {}", subscriber_name, event);
                for callback in callbacks {
                    // 异步执行回调
                    let data_clone = data.clone();
                    let callback_clone = callback.clone();
                    tokio::spawn(async move {
                        (callback_clone)(data_clone);
                    });
                }
            }
        }

        info!("事件发布完成: {}", plugin_event.id);
        Ok(())
    }

    /// 订阅事件
    pub async fn subscribe_event(
        &self,
        plugin_name: &str,
        event: &str,
        callback: EventCallback,
    ) -> Result<(), String> {
        info!("订阅事件: {} 插件: {}", event, plugin_name);

        let mut event_subscriptions = self.event_subscriptions.write().await;
        let subscribers = event_subscriptions
            .entry(event.to_string())
            .or_insert_with(std::collections::HashMap::new);
        let callbacks = subscribers
            .entry(plugin_name.to_string())
            .or_insert_with(Vec::new);
        callbacks.push(callback);

        info!("事件订阅成功: {} 插件: {}", event, plugin_name);
        Ok(())
    }

    /// 取消订阅事件
    pub async fn unsubscribe_event(&self, plugin_name: &str, event: &str) -> Result<(), String> {
        info!("取消订阅事件: {} 插件: {}", event, plugin_name);

        let mut event_subscriptions = self.event_subscriptions.write().await;
        if let Some(subscribers) = event_subscriptions.get_mut(event) {
            subscribers.remove(plugin_name);
            // 如果事件没有订阅者，删除事件
            if subscribers.is_empty() {
                event_subscriptions.remove(event);
            }
        }

        info!("事件取消订阅成功: {} 插件: {}", event, plugin_name);
        Ok(())
    }

    /// 获取消息历史
    pub async fn get_message_history(&self, limit: usize) -> Result<Vec<PluginMessage>, String> {
        let message_history = self.message_history.read().await;
        let history: Vec<PluginMessage> =
            message_history.iter().rev().take(limit).cloned().collect();
        Ok(history)
    }

    /// 获取事件订阅列表
    pub async fn get_event_subscriptions(
        &self,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
        let event_subscriptions = self.event_subscriptions.read().await;
        let mut subscriptions = std::collections::HashMap::new();

        for (event, subscribers) in event_subscriptions.iter() {
            let subscriber_names: Vec<String> = subscribers.keys().cloned().collect();
            subscriptions.insert(event.clone(), subscriber_names);
        }

        Ok(subscriptions)
    }

    /// 检查消息通道是否存在
    pub async fn message_channel_exists(&self, plugin_name: &str) -> bool {
        let message_channels = self.message_channels.read().await;
        message_channels.contains_key(plugin_name)
    }

    /// 移除消息通道
    pub async fn remove_message_channel(&self, plugin_name: &str) -> Result<(), String> {
        info!("移除消息通道: {}", plugin_name);

        let mut message_channels = self.message_channels.write().await;
        if message_channels.remove(plugin_name).is_none() {
            return Err(format!("消息通道不存在: {}", plugin_name));
        }

        // 同时移除该插件的所有事件订阅
        let mut event_subscriptions = self.event_subscriptions.write().await;
        // 收集需要删除的事件
        let mut events_to_remove = Vec::new();

        for (event, subscribers) in event_subscriptions.iter_mut() {
            subscribers.remove(plugin_name);
            // 如果事件没有订阅者，标记为删除
            if subscribers.is_empty() {
                events_to_remove.push(event.clone());
            }
        }

        // 删除标记的事件
        for event in events_to_remove {
            event_subscriptions.remove(&event);
        }

        info!("消息通道移除成功: {}", plugin_name);
        Ok(())
    }
}
