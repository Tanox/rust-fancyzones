//! 快速切换热键录入文本的纯解析：空串清除、末位数字录制、非法字符拒绝。

/// 解析录入文本：`Ok(Some(k))` 录制数字 `k`、`Ok(None)` 清除、`Err(())` 非法输入。
/// 连续输入数字时取最后按下的数字，符合「按键即录制」语义。
pub(super) fn parse_input(raw: &str) -> Result<Option<i32>, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    let last = trimmed
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .ok_or(())?;
    Ok(Some(last as i32))
}

#[cfg(test)]
mod tests {
    use super::parse_input;

    #[test]
    fn recorded_input_accepts_digits_and_empty_and_rejects_letters() {
        assert_eq!(parse_input(""), Ok(None));
        assert_eq!(parse_input("   "), Ok(None));
        assert_eq!(parse_input("3"), Ok(Some(3)));
        assert_eq!(parse_input(" 9 "), Ok(Some(9)));
        // 连续按键取最后按下的数字（按键即录制）
        assert_eq!(parse_input("07"), Ok(Some(7)));
        assert_eq!(parse_input("10"), Ok(Some(0)));
        assert_eq!(parse_input("a"), Err(()));
        assert_eq!(parse_input("3a"), Err(()));
        assert_eq!(parse_input("-1"), Err(()));
    }
}
