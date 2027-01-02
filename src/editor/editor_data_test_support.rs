//! 编辑器数据层单测共用的临时目录与 JSON 夹具（测试专用）。

use std::fs;
use std::path::{Path, PathBuf};

pub(super) const GRID_UUID: &str = "{11111111-2222-3333-4444-555555555555}";
pub(super) const OTHER_UUID: &str = "{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}";

pub(super) fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-editor-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn write(dir: &Path, name: &str, text: &str) {
    fs::write(dir.join(name), text).unwrap();
}

pub(super) fn grid_fixture() -> &'static str {
    r#"{
      "custom-layouts": [
        {
          "uuid": "{11111111-2222-3333-4444-555555555555}",
          "name": "ProbeGrid",
          "type": "grid",
          "extra-node": { "keep": true },
          "info": {
            "rows": 2,
            "columns": 2,
            "rows-percentage": [5000, 5000],
            "columns-percentage": [5000, 5000],
            "cell-child-map": [[0, 1], [2, 3]],
            "show-spacing": true,
            "spacing": 0,
            "sensitivity-radius": 20,
            "unknown-info": "keep"
          }
        }
      ]
    }"#
}

pub(super) fn applied_fixture() -> String {
    format!(
        r#"{{
      "applied-layouts": [
        {{
          "device": {{ "monitor": "PROBE", "monitor-number": 1 }},
          "applied-layout": {{ "uuid": "{GRID_UUID}", "type": "custom", "show-spacing": true, "spacing": 0 }}
        }},
        {{
          "device": {{ "monitor": "OTHER", "monitor-number": 2 }},
          "applied-layout": {{ "uuid": "{OTHER_UUID}", "type": "custom", "show-spacing": false, "spacing": 16 }}
        }}
      ]
    }}"#
    )
}
