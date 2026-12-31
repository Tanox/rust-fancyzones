//! 运行时语言状态与探测优先级测试：持全局配置锁串行改写进程级状态。

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::MutexGuard;

use crate::platform::CONFIG_ENV_LOCK;

use super::*;

/// 用例守卫：持锁 + 隔离配置目录 + 清空 env，结束时恢复环境与当前语言。
struct TestGuard {
    _lock: MutexGuard<'static, ()>,
    dir: PathBuf,
    old_lang: Option<OsString>,
    old_cfg: Option<OsString>,
    old_current: Lang,
}

impl TestGuard {
    fn new(tag: &str) -> Self {
        let lock = CONFIG_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old_lang = std::env::var_os("RUST_FANCYZONES_LANG");
        let old_cfg = std::env::var_os("RUST_FANCYZONES_CONFIG_DIR");
        let old_current = lang();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("fz-lang-rt-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("创建临时配置目录");
        std::env::remove_var("RUST_FANCYZONES_LANG");
        std::env::set_var("RUST_FANCYZONES_CONFIG_DIR", &dir);
        Self {
            _lock: lock,
            dir,
            old_lang,
            old_cfg,
            old_current,
        }
    }

    fn set_env_lang(&self, code: &str) {
        std::env::set_var("RUST_FANCYZONES_LANG", code);
    }

    fn clear_env_lang(&self) {
        std::env::remove_var("RUST_FANCYZONES_LANG");
    }

    fn pref_file(&self) -> PathBuf {
        self.dir.join("language.json")
    }
}

impl Drop for TestGuard {
    fn drop(&mut self) {
        restore_var("RUST_FANCYZONES_LANG", self.old_lang.take());
        restore_var("RUST_FANCYZONES_CONFIG_DIR", self.old_cfg.take());
        set(self.old_current);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn restore_var(name: &str, value: Option<OsString>) {
    match value {
        Some(value) => std::env::set_var(name, value),
        None => std::env::remove_var(name),
    }
}

#[test]
fn detection_follows_env_then_pref_then_system() {
    let guard = TestGuard::new("priority");
    assert_eq!(super::detect::detect(), super::detect::system_lang());
    super::pref::write(Choice::Lang(Lang::Fr)).expect("写偏好");
    assert_eq!(super::detect::detect(), Lang::Fr);
    assert_eq!(choice(), Choice::Lang(Lang::Fr));
    assert_eq!(super::pref::load(), Choice::Lang(Lang::Fr));

    guard.set_env_lang("de");
    assert_eq!(super::detect::detect(), Lang::De);
    assert_eq!(choice(), Choice::Lang(Lang::De));

    guard.set_env_lang("lt"); // 不支持的代码视为未设置
    assert_eq!(super::detect::detect(), Lang::Fr);

    guard.clear_env_lang();
    assert_eq!(super::detect::detect(), Lang::Fr);

    super::pref::write(Choice::System).expect("写跟随系统");
    assert_eq!(super::pref::load(), Choice::System);
    assert_eq!(super::detect::detect(), super::detect::system_lang());
}

#[test]
fn apply_persists_preference_and_switches_immediately() {
    let guard = TestGuard::new("apply");
    assert_eq!(apply(Choice::Lang(Lang::Ru)), Lang::Ru);
    assert_eq!(lang(), Lang::Ru);
    assert_eq!(t("btn_save"), lookup(Lang::Ru, "btn_save"));
    assert_eq!(super::pref::load(), Choice::Lang(Lang::Ru));
    assert!(guard.pref_file().exists());

    assert_eq!(apply(Choice::System), super::detect::system_lang());
    assert_eq!(lang(), super::detect::system_lang());
    assert_eq!(super::pref::load(), Choice::System);

    // env 存在：仍写偏好，但返回与生效语言是 env 语言
    guard.set_env_lang("ja");
    assert_eq!(apply(Choice::Lang(Lang::Es)), Lang::Ja);
    assert_eq!(lang(), Lang::Ja);
    assert_eq!(super::pref::load(), Choice::Lang(Lang::Es));
    assert_eq!(choice(), Choice::Lang(Lang::Ja));
}

#[test]
fn set_updates_runtime_language_immediately() {
    let _guard = TestGuard::new("set");
    for lang_value in Lang::ALL {
        set(lang_value);
        assert_eq!(lang(), lang_value);
        assert_eq!(t("tray_menu_exit"), lookup(lang_value, "tray_menu_exit"));
    }
}

#[test]
fn choice_roundtrips_combo_index() {
    assert_eq!(Choice::System.combo_index(), 0);
    assert_eq!(Choice::from_combo_index(0), Choice::System);
    assert_eq!(Choice::System.lang(), None);
    for (index, lang_value) in Lang::ALL.iter().enumerate() {
        let choice_value = Choice::Lang(*lang_value);
        assert_eq!(choice_value.combo_index(), index + 1);
        assert_eq!(Choice::from_combo_index(index + 1), choice_value);
        assert_eq!(choice_value.lang(), Some(*lang_value));
    }
    assert_eq!(Choice::from_combo_index(99), Choice::System);
}
