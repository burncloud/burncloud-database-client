-- 回滚索引创建
-- 迁移版本: 005

-- 删除部分索引
DROP INDEX IF EXISTS idx_system_logs_errors;
DROP INDEX IF EXISTS idx_request_logs_errors;

-- 删除复合索引
DROP INDEX IF EXISTS idx_system_logs_time_level;
DROP INDEX IF EXISTS idx_request_logs_deployment_time_desc;
DROP INDEX IF EXISTS idx_model_metrics_deployment_time_desc;

-- 删除防火墙规则表索引
DROP INDEX IF EXISTS idx_firewall_rules_source_ip;
DROP INDEX IF EXISTS idx_firewall_rules_is_enabled;

-- 删除API密钥表索引
DROP INDEX IF EXISTS idx_api_keys_expires_at;
DROP INDEX IF EXISTS idx_api_keys_is_active;
DROP INDEX IF EXISTS idx_api_keys_key_hash;

-- 删除用户设置表索引
DROP INDEX IF EXISTS idx_user_settings_user_id;

-- 删除系统日志表索引
DROP INDEX IF EXISTS idx_system_logs_deployment_id;
DROP INDEX IF EXISTS idx_system_logs_component;
DROP INDEX IF EXISTS idx_system_logs_level;
DROP INDEX IF EXISTS idx_system_logs_timestamp;

-- 删除请求日志表索引
DROP INDEX IF EXISTS idx_request_logs_deployment_timestamp;
DROP INDEX IF EXISTS idx_request_logs_client_ip;
DROP INDEX IF EXISTS idx_request_logs_status_code;
DROP INDEX IF EXISTS idx_request_logs_timestamp;
DROP INDEX IF EXISTS idx_request_logs_deployment_id;

-- 删除模型性能指标表索引
DROP INDEX IF EXISTS idx_model_metrics_deployment_timestamp;
DROP INDEX IF EXISTS idx_model_metrics_timestamp;
DROP INDEX IF EXISTS idx_model_metrics_deployment_id;

-- 删除系统监控指标表索引
DROP INDEX IF EXISTS idx_system_metrics_timestamp_date;
DROP INDEX IF EXISTS idx_system_metrics_timestamp;

-- 删除模型部署表索引
DROP INDEX IF EXISTS idx_model_deployments_port;
DROP INDEX IF EXISTS idx_model_deployments_status;
DROP INDEX IF EXISTS idx_model_deployments_model_id;

-- 删除AI模型表索引
DROP INDEX IF EXISTS idx_ai_models_created_at;
DROP INDEX IF EXISTS idx_ai_models_provider;
DROP INDEX IF EXISTS idx_ai_models_type;
DROP INDEX IF EXISTS idx_ai_models_status;