//! 词条分片注册表：每种语言 2 个分片（`*_a.rs` / `*_b.rs`），按 `Lang` 合并为编译期视图。

use super::lang::Lang;
use super::{
    de_a, de_b, en_a, en_b, es_a, es_b, fr_a, fr_b, ja_a, ja_b, ko_a, ko_b, pt_a, pt_b, ru_a, ru_b,
    zh_cn_a, zh_cn_b, zh_tw_a, zh_tw_b,
};

/// 单个词条分片（编译期常量，零运行时分配）。
pub(super) type Pairs = &'static [(&'static str, &'static str)];

pub(super) const ZH_CN: &[Pairs] = &[zh_cn_a::PAIRS, zh_cn_b::PAIRS];
const ZH_TW: &[Pairs] = &[zh_tw_a::PAIRS, zh_tw_b::PAIRS];
const EN: &[Pairs] = &[en_a::PAIRS, en_b::PAIRS];
const JA: &[Pairs] = &[ja_a::PAIRS, ja_b::PAIRS];
const KO: &[Pairs] = &[ko_a::PAIRS, ko_b::PAIRS];
const DE: &[Pairs] = &[de_a::PAIRS, de_b::PAIRS];
const FR: &[Pairs] = &[fr_a::PAIRS, fr_b::PAIRS];
const ES: &[Pairs] = &[es_a::PAIRS, es_b::PAIRS];
const RU: &[Pairs] = &[ru_a::PAIRS, ru_b::PAIRS];
const PT: &[Pairs] = &[pt_a::PAIRS, pt_b::PAIRS];

/// 语言对应的 2 个词条分片。
pub(super) fn parts(lang: Lang) -> &'static [Pairs] {
    match lang {
        Lang::ZhCn => ZH_CN,
        Lang::ZhTw => ZH_TW,
        Lang::En => EN,
        Lang::Ja => JA,
        Lang::Ko => KO,
        Lang::De => DE,
        Lang::Fr => FR,
        Lang::Es => ES,
        Lang::Ru => RU,
        Lang::Pt => PT,
    }
}
