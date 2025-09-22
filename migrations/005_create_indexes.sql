-- 创建索引和性能优化
-- 迁移版本: 005

-- AI模型表索引
CREATE INDEX idx_ai_models_status ON ai_models(status);
CREATE INDEX idx_ai_models_type ON ai_models(model_type);
CREATE INDEX idx_ai_models_provider ON ai_models(provider);
CREATE INDEX idx_ai_models_created_at ON ai_models(created_at);

-- 模型部署表索引
CREATE INDEX idx_model_deployments_model_id ON model_deployments(model_id);
CREATE INDEX idx_model_deployments_status ON model_deployments(status);
CREATE INDEX idx_model_deployments_port ON model_deployments(port);

-- 系统监控指标表索引
CREATE INDEX idx_system_metrics_timestamp ON system_metrics(timestamp);
-- 创建分区表索引 (按时间分区)
CREATE INDEX idx_system_metrics_timestamp_date ON system_metrics(DATE(timestamp));

-- 模型性能指标表索引
CREATE INDEX idx_model_metrics_deployment_id ON model_metrics(deployment_id);
CREATE INDEX idx_model_metrics_timestamp ON model_metrics(timestamp);
CREATE INDEX idx_model_metrics_deployment_timestamp ON model_metrics(deployment_id, timestamp);

-- 请求日志表索引
CREATE INDEX idx_request_logs_deployment_id ON request_logs(deployment_id);
CREATE INDEX idx_request_logs_timestamp ON request_logs(timestamp);
CREATE INDEX idx_request_logs_status_code ON request_logs(status_code);
CREATE INDEX idx_request_logs_client_ip ON request_logs(client_ip);
CREATE INDEX idx_request_logs_deployment_timestamp ON request_logs(deployment_id, timestamp);

-- 系统日志表索引
CREATE INDEX idx_system_logs_timestamp ON system_logs(timestamp);
CREATE INDEX idx_system_logs_level ON system_logs(level);
CREATE INDEX idx_system_logs_component ON system_logs(component);
CREATE INDEX idx_system_logs_deployment_id ON system_logs(deployment_id);

-- 用户设置表索引
CREATE INDEX idx_user_settings_user_id ON user_settings(user_id);

-- API密钥表索引
CREATE INDEX idx_api_keys_key_hash ON api_keys(key_hash);
CREATE INDEX idx_api_keys_is_active ON api_keys(is_active);
CREATE INDEX idx_api_keys_expires_at ON api_keys(expires_at);

-- 防火墙规则表索引
CREATE INDEX idx_firewall_rules_is_enabled ON firewall_rules(is_enabled);
CREATE INDEX idx_firewall_rules_source_ip ON firewall_rules(source_ip);

-- 创建复合索引优化常用查询
CREATE INDEX idx_model_metrics_deployment_time_desc ON model_metrics(deployment_id, timestamp DESC);
CREATE INDEX idx_request_logs_deployment_time_desc ON request_logs(deployment_id, timestamp DESC);
CREATE INDEX idx_system_logs_time_level ON system_logs(timestamp DESC, level);

-- 为时间序列数据创建部分索引
CREATE INDEX idx_request_logs_errors ON request_logs(timestamp, deployment_id)
    WHERE status_code >= 400;

CREATE INDEX idx_system_logs_errors ON system_logs(timestamp, component)
    WHERE level IN ('error', 'warn');