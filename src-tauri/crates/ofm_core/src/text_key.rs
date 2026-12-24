//! A translation key with its values, as one string: `key?name=value&other=value`.

use std::fmt::Display;

/// `key` with `params` after it, in the order given; `key` alone when there are none. The screen
/// (`src/utils/backendI18n.ts`) and the MCP server split it again. Values are written as they are,
/// so one that can hold `&` or `=` needs encoding first.
pub fn key_with_params(key: &str, params: &[(&str, &dyn Display)]) -> String {
    let mut text = key.to_string();
    for (index, (name, value)) in params.iter().enumerate() {
        text.push(if index == 0 { '?' } else { '&' });
        text.push_str(name);
        text.push('=');
        text.push_str(&value.to_string());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::key_with_params;

    /// Given a key with no value, one value and two values of different types
    /// When it is written as one string
    /// Then the first value follows `?`, the next `&`, and the key alone gets neither
    #[test]
    fn values_follow_the_key_in_the_order_given() {
        assert_eq!(key_with_params("be.error.a", &[]), "be.error.a");
        assert_eq!(
            key_with_params("be.error.a", &[("budget", &-5_i64)]),
            "be.error.a?budget=-5"
        );
        assert_eq!(
            key_with_params("be.error.a", &[("max", &3_usize), ("name", &"Ana Sá")]),
            "be.error.a?max=3&name=Ana Sá"
        );
    }
}
