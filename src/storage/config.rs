use std::fs;
use std::path::{Path, PathBuf};

use crate::model::profile::{AppConfig, CONFIG_SCHEMA_VERSION, Profile};

/// 返回默认配置文件路径：`%APPDATA%\autoclicker\config.json`（回退至可执行文件同目录）。
pub fn default_config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.trim().is_empty()
    {
        return PathBuf::from(appdata)
            .join("autoclicker")
            .join("config.json");
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        return dir.join("autoclicker-config.json");
    }
    PathBuf::from("autoclicker-config.json")
}

/// 从指定路径加载配置；文件不存在或解析失败时返回默认配置及提示信息。
pub fn load_config(path: &Path) -> (AppConfig, Option<String>) {
    if !path.exists() {
        return (AppConfig::default(), None);
    }
    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<AppConfig>(&raw) {
            Ok(mut cfg) => {
                cfg.schema_version = CONFIG_SCHEMA_VERSION;
                cfg.ensure_valid();
                (cfg, None)
            }
            Err(err) => (
                AppConfig::default(),
                Some(format!("配置文件解析失败，已回退默认配置: {err}")),
            ),
        },
        Err(err) => (
            AppConfig::default(),
            Some(format!("读取配置文件失败，已回退默认配置: {err}")),
        ),
    }
}

/// 原子写入配置文件（先写 `.tmp` 再替换），避免异常中断损坏已有配置。
pub fn save_config(path: &Path, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let json = serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json).map_err(|e| format!("写入临时配置文件失败: {e}"))?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path).map_err(|e| format!("替换配置文件失败: {e}"))?;
    Ok(())
}

/// 将单套预设方案导出为格式化 JSON 文件。
pub fn export_profile(path: &Path, profile: &Profile) -> Result<(), String> {
    let json = serde_json::to_string_pretty(profile).map_err(|e| format!("序列化方案失败: {e}"))?;
    fs::write(path, json).map_err(|e| format!("导出文件写入失败: {e}"))
}

/// 从 JSON 文件导入预设方案（兼容单方案 JSON 与整份配置文件 JSON）。
pub fn import_profiles(path: &Path) -> Result<Vec<Profile>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("读取导入文件失败: {e}"))?;
    if let Ok(profile) = serde_json::from_str::<Profile>(&raw) {
        return Ok(vec![profile]);
    }
    if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw)
        && !cfg.profiles.is_empty()
    {
        return Ok(cfg.profiles);
    }
    Err("JSON 格式不符合预设方案或配置文件结构".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_save_and_load_config() {
        let dir = std::env::temp_dir().join(format!("autoclicker_test_{}", fastrand::u64(..)));
        let path = dir.join("config.json");
        let mut cfg = AppConfig {
            always_on_top: true,
            ..Default::default()
        };
        cfg.active_profile_mut().name = "测试方案".to_owned();

        save_config(&path, &cfg).expect("save should succeed");
        let (loaded, warning) = load_config(&path);
        assert!(warning.is_none());
        assert_eq!(loaded, cfg);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_and_import_single_profile() {
        let dir = std::env::temp_dir().join(format!("autoclicker_export_{}", fastrand::u64(..)));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("preset.json");
        let mut profile = Profile::default_profile();
        profile.name = "游戏挂机方案".to_owned();

        export_profile(&path, &profile).unwrap();
        let imported = import_profiles(&path).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].name, "游戏挂机方案");

        let _ = fs::remove_dir_all(&dir);
    }
}
