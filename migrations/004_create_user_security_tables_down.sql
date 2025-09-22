-- 回滚用户设置和安全表
-- 迁移版本: 004

DROP TRIGGER IF EXISTS update_security_configs_updated_at ON security_configs;
DROP TRIGGER IF EXISTS update_user_settings_updated_at ON user_settings;
DROP TABLE IF EXISTS firewall_rules;
DROP TABLE IF EXISTS api_keys;
DROP TABLE IF EXISTS security_configs;
DROP TABLE IF EXISTS user_settings;