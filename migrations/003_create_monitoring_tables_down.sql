-- 回滚监控和指标表
-- 迁移版本: 003

DROP TABLE IF EXISTS system_logs;
DROP TABLE IF EXISTS request_logs;
DROP TABLE IF EXISTS model_metrics;
DROP TABLE IF EXISTS system_metrics;