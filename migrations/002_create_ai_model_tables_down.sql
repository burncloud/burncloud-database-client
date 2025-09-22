-- 回滚AI模型管理表
-- 迁移版本: 002

DROP TRIGGER IF EXISTS update_model_deployments_updated_at ON model_deployments;
DROP TRIGGER IF EXISTS update_ai_models_updated_at ON ai_models;
DROP FUNCTION IF EXISTS update_updated_at_column();
DROP TABLE IF EXISTS model_deployments;
DROP TABLE IF EXISTS ai_models;