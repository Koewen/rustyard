use crate::api::Coverage;
use crate::registry::Index;

pub fn and_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    joined(items, "和")
}

pub fn or_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    joined(items, "或")
}

fn joined<'a>(items: impl IntoIterator<Item = &'a str>, word: &str) -> String {
    let items: Vec<&str> = items.into_iter().collect();
    match items.as_slice() {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} {word} {last}", rest.join("、")),
    }
}

fn names(index: &Index, ids: &[String]) -> Vec<String> {
    ids.iter().map(|id| index.feature_name(id).to_string()).collect()
}

fn feature_names(index: &Index, ids: &[String], join: fn(Vec<&str>) -> String) -> String {
    let names = names(index, ids);
    join(names.iter().map(String::as_str).collect())
}

/// How much of what was asked an app is known to have: "Split panes partly,
/// Tabs unknown". With `count`, it starts with "2 of 3 features" when the app
/// has any of them. Empty when the app fully has every feature asked and
/// `count` is false.
pub fn coverage_note(index: &Index, c: &Coverage, count: bool) -> String {
    let list = |ids: &[String]| feature_names(index, ids, |v| and_list(v));
    let asked = c.has.len() + c.partly.len() + c.lacks.len() + c.planned.len() + c.unknown.len();
    let has = c.has.len() + c.partly.len();
    let mut parts = Vec::new();
    if count && has > 0 {
        parts.push(format!("{has} / {asked} 项功能"));
    }
    if !c.partly.is_empty() {
        parts.push(format!("{} 部分支持", list(&c.partly)));
    }
    if !c.lacks.is_empty() {
        parts.push(format!("缺少 {}", list(&c.lacks)));
    }
    if !c.planned.is_empty() {
        parts.push(format!("{} 计划中", list(&c.planned)));
    }
    if !c.unknown.is_empty() {
        parts.push(format!("{} 未知", list(&c.unknown)));
    }
    parts.join("，")
}

/// The line about apps no claim speaks of for a needed feature.
///
/// `unknown` is how many such apps there are and `listed` how many apps the
/// search lists. When `shown` is false they were left out: "21 more apps have
/// no claim yet for Split panes: unknown, not missing." When `shown` is true
/// they are in the list: "21 of these apps have no claim yet for ...".
/// `None` when there are none.
pub fn unknown_line(index: &Index, need: &[String], unknown: usize, _listed: usize, shown: bool) -> Option<String> {
    if unknown == 0 || need.is_empty() {
        return None;
    }
    let features = feature_names(index, need, |v| or_list(v));
    let apps = match (shown, unknown) {
        (true, 1) => "其中 1 个应用".to_string(),
        (true, n) => format!("其中 {n} 个应用"),
        (false, n) => match n {
            1 => "另有 1 个应用".to_string(),
            n => format!("另有 {n} 个应用"),
        },
    };
    Some(format!("{apps}尚无 {features} 的功能声明：未知，并非不支持。"))
}

pub fn show_unknown(_unknown: usize) -> &'static str {
    "也显示"
}

pub fn hide_unknown(_unknown: usize) -> &'static str {
    "隐藏"
}

pub fn too_many_features() -> String {
    format!(
        "一次最多选择 {} 项功能，请先取消一项再选。",
        crate::search::MOST_FEATURES
    )
}

/// `narrowed`: words or other filters narrowed the search as well.
pub fn nothing_known(index: &Index, need: &[String], narrowed: bool) -> String {
    let needed = feature_names(index, need, |v| and_list(v));
    match narrowed {
        false => format!("没有已知具备 {needed} 的应用。"),
        true => format!("没有已知具备 {needed} 且符合当前搜索的应用。"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::feature_tests;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn lists_read_like_sentences() {
        assert_eq!(and_list([]), "");
        assert_eq!(and_list(["a"]), "a");
        assert_eq!(and_list(["a", "b", "c"]), "a, b and c");
        assert_eq!(or_list(["a", "b"]), "a or b");
    }

    #[test]
    fn coverage_says_only_what_is_not_fully_known() {
        let index = feature_tests::index();
        let c = Coverage {
            has: ids(&["gpu-rendering"]),
            partly: ids(&["splits"]),
            unknown: ids(&["vim-keybindings"]),
            ..Coverage::default()
        };
        assert_eq!(
            coverage_note(&index, &c, true),
            "2 of 3 features, Split panes partly, Vim keybindings unknown"
        );
        assert_eq!(
            coverage_note(&index, &c, false),
            "Split panes partly, Vim keybindings unknown"
        );
        let full = Coverage {
            has: ids(&["splits"]),
            ..Coverage::default()
        };
        assert_eq!(coverage_note(&index, &full, false), "");
    }

    #[test]
    fn unknown_apps_are_never_called_missing() {
        let index = feature_tests::index();
        let need = ids(&["splits", "vim-keybindings"]);
        assert_eq!(
            unknown_line(&index, &need, 21, 2, false).unwrap(),
            "21 more apps have no claim yet for Split panes or Vim keybindings: unknown, not missing."
        );
        assert_eq!(
            unknown_line(&index, &need[..1], 1, 0, false).unwrap(),
            "1 app has no claim yet for Split panes: unknown, not missing."
        );
        assert_eq!(
            unknown_line(&index, &need[..1], 5, 7, true).unwrap(),
            "5 of these apps have no claim yet for Split panes: unknown, not missing."
        );
        assert_eq!(unknown_line(&index, &need, 0, 2, false), None);
        assert_eq!(show_unknown(1), "Show it too");
        assert_eq!(show_unknown(2), "Show them too");
        assert_eq!(hide_unknown(1), "Hide it");
        assert_eq!(
            nothing_known(&index, &need, true),
            "No app known to have Split panes and Vim keybindings matches this search."
        );
    }
}
