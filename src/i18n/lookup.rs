//! 词条查表：逐分片线性查找 → 简中分片兜底 → 原样返回 key。

use super::lang::Lang;
use super::runtime::lang;
use super::tables::{self, Pairs};

/// 在给定分片组里按键查找，命中即返回。
fn find(key: &'static str, parts: &'static [Pairs]) -> Option<&'static str> {
    for part in parts {
        if let Some((_, value)) = part.iter().find(|(k, _)| *k == key) {
            return Some(*value);
        }
    }
    None
}

/// 指定分片组查表：缺失时回退简中分片，再缺失则原样返回 key。
pub(super) fn lookup_in(key: &'static str, parts: &'static [Pairs]) -> &'static str {
    find(key, parts)
        .or_else(|| find(key, tables::ZH_CN))
        .unwrap_or(key)
}

/// 取指定语言的词条；缺失时回退简中，再缺失则原样返回 key。
pub fn lookup(lang: Lang, key: &'static str) -> &'static str {
    lookup_in(key, tables::parts(lang))
}

/// 取当前生效语言的词条。
pub fn t(key: &'static str) -> &'static str {
    lookup(lang(), key)
}

/// 取当前词条并替换 `{0}` / `{1}` / … 占位符。
pub fn tf(key: &'static str, args: &[&str]) -> String {
    format_template(t(key), args)
}

/// 替换模板里的 `{n}` 占位符；越界或非法占位符原样保留。
pub fn format_template(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(pos) = rest.find('{') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let Some(end) = after.find('}') else {
            out.push('{');
            rest = after;
            continue;
        };
        let token = &after[..end];
        if let Ok(index) = token.parse::<usize>() {
            if let Some(arg) = args.get(index) {
                out.push_str(arg);
            } else {
                out.push('{');
                out.push_str(token);
                out.push('}');
            }
        } else {
            out.push('{');
            out.push_str(token);
            out.push('}');
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}
