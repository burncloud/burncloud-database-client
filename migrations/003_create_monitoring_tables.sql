-- 创建监控和指标相关表
-- 迁移版本: 003

-- 系统监控指标表
CREATE TABLE system_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    cpu_usage DECIMAL(5,2) NOT NULL,
    memory_usage DECIMAL(5,2) NOT NULL,
    memory_total BIGINT NOT NULL,
    disk_usage DECIMAL(5,2) NOT NULL,
    disk_total BIGINT NOT NULL,
    gpu_usage DECIMAL(5,2),
    gpu_memory_usage DECIMAL(5,2),
    network_rx BIGINT NOT NULL DEFAULT 0,
    network_tx BIGINT NOT NULL DEFAULT 0
);

-- 模型性能指标表
CREATE TABLE model_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    deployment_id UUID NOT NULL REFERENCES model_deployments(id) ON DELETE CASCADE,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    request_count BIGINT NOT NULL DEFAULT 0,
    error_count BIGINT NOT NULL DEFAULT 0,
    average_response_time DECIMAL(10,3) NOT NULL DEFAULT 0,
    tokens_per_second DECIMAL(10,2) NOT NULL DEFAULT 0,
    concurrent_requests INTEGER NOT NULL DEFAULT 0,
    queue_length INTEGER NOT NULL DEFAULT 0,
    memory_usage DECIMAL(5,2) NOT NULL DEFAULT 0
);

-- 请求日志表
CREATE TABLE request_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    deployment_id UUID NOT NULL REFERENCES model_deployments(id) ON DELETE CASCADE,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    method VARCHAR(10) NOT NULL,
    endpoint VARCHAR(255) NOT NULL,
    status_code INTEGER NOT NULL,
    response_time_ms BIGINT NOT NULL,
    input_tokens INTEGER,
    output_tokens INTEGER,
    user_id VARCHAR(255),
    client_ip INET NOT NULL,
    user_agent TEXT,
    error_message TEXT
);

-- 系统日志表
CREATE TABLE system_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    level VARCHAR(10) NOT NULL,
    component VARCHAR(100) NOT NULL,
    message TEXT NOT NULL,
    context JSONB DEFAULT '{}'::jsonb,
    deployment_id UUID REFERENCES model_deployments(id) ON DELETE SET NULL,
    model_id UUID REFERENCES ai_models(id) ON DELETE SET NULL
);