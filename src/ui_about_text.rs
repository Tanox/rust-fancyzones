//! 关于卡片的词条拆分：应用名、信息区两行与「标签：值」拆分。
//! 从 `ui_about.rs` 拆出（腾出行数空间），并在这里按 10 语言遍历自测。

use crate::i18n;

/// 标题取 `about_version` 模板里 `{0}` 之前的应用名，取不到时回退字面量。
pub(super) fn about_title() -> String {
    let head = i18n::t("about_version").split("{0}").next().unwrap_or("");
    match head.trim() {
        "" => "rust-fancyzones".to_string(),
        name => name.to_string(),
    }
}

/// 信息区两行：平台（带架构）与许可，全部复用现有 i18n 词条。
pub(super) fn about_rows() -> Vec<(Option<String>, String)> {
    let lines = [platform_line(), i18n::t("about_license").to_string()];
    lines.iter().map(|line| split_label(line)).collect()
}

/// 当前语言的平台信息行（带编译架构）。
fn platform_line() -> String {
    i18n::tf("about_platform", &[std::env::consts::ARCH])
}

/// 在第一个半角/全角冒号处拆成「标签 / 值」；无冒号或任一侧为空时整串当值。
pub(super) fn split_label(line: &str) -> (Option<String>, String) {
    let cut = line
        .char_indices()
        .find(|(_, ch)| *ch == ':' || *ch == '：')
        .map(|(index, ch)| (index, ch.len_utf8()));
    let Some((index, width)) = cut else {
        return (None, line.trim().to_string());
    };
    let label = line[..index].trim();
    let value = line[index + width..].trim();
    if label.is_empty() || value.is_empty() {
        return (None, line.trim().to_string());
    }
    (Some(label.to_string()), value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{format_template, lookup, Lang};

    /// 10 语言真实文案都必须能拆出非空的「标签 / 值」（值必须是原串结尾）。
    #[test]
    fn splits_label_and_value_for_all_languages() {
        for lang in Lang::ALL {
            let lines = [
                format_template(lookup(lang, "about_platform"), &[std::env::consts::ARCH]),
                lookup(lang, "about_license").to_string(),
            ];
            for line in lines {
                let (label, value) = split_label(&line);
                let label = label.unwrap_or_default();
                assert!(!label.is_empty(), "{lang:?} 文案缺标签：{line}");
                assert!(!value.is_empty(), "{lang:?} 文案缺值：{line}");
                let cut = line.find([':', '：']).unwrap_or(0);
                assert_eq!(label, line[..cut].trim(), "标签拆分错误：{line}");
                assert!(line.ends_with(&value), "值拆分错误：{line}");
            }
        }
    }

    /// 10 语言的标题与两行信息都必须非空（`about_version` 必须保留 `{0}`）。
    #[test]
    fn about_texts_are_non_empty_for_all_languages() {
        for lang in Lang::ALL {
            let version = lookup(lang, "about_version");
            assert!(
                version.contains("{0}"),
                "{lang:?} 的 about_version 缺 {{0}}"
            );
            assert!(
                !lookup(lang, "about_desc").is_empty(),
                "{lang:?} 的描述为空"
            );
            assert!(
                !lookup(lang, "about_platform").is_empty(),
                "{lang:?} 的平台行为空"
            );
            assert!(
                !lookup(lang, "about_license").is_empty(),
                "{lang:?} 的许可行为空"
            );
        }
    }

    #[test]
    fn keeps_line_whole_without_colon_or_with_empty_side() {
        for line in ["no colon here", "：value", "label：", "  :  ", ""] {
            assert_eq!(split_label(line), (None, line.trim().to_string()), "{line}");
        }
    }
}
