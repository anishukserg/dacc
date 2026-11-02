//! Ответ `cargo dacc init`: дерево созданного, следующая команда приземления и машинный вид.

use super::files::{PROFILE, WORK};
use crate::format::string;
use std::collections::BTreeMap;

/// Итог команды: что создано, что изменено и что делать дальше.
pub(super) struct Done {
    /// Каталог реестра от корня дерева.
    pub(super) doc: String,
    /// Запуск с `--dry-run`: ничего не записано.
    pub(super) dry_run: bool,
    /// Созданные пути от корня дерева, файлами.
    pub(super) created: Vec<String>,
    /// Изменённые пути: корневой манифест и `Cargo.lock`.
    pub(super) changed: Vec<String>,
    /// Команда приземления первой работы.
    pub(super) land: String,
    /// Замечания, которые не отказ.
    pub(super) notes: Vec<String>,
}

/// Команда после приземления.
pub(super) const HOOKS: &str = "cargo dacc hooks install";

/// Слово оболочки: как есть, если в нём только безопасные знаки, иначе в одинарных кавычках.
pub(super) fn quote(word: &str) -> String {
    let plain = !word.is_empty()
        && word.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '_' | '-' | '.' | '/' | ':' | '=' | '@' | '%' | '+' | ',')
        });
    if plain {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

/// Команда приземления первой работы: ровно то, что владелец вводит дальше. Профиль владельца
/// объявлен в записи допуска, а ослабление — выдача прав и граница одобренных выдач — названо
/// трейлером, без которого сообщение коммита отказывает.
pub(super) fn land_command(subject: &str, paths: &[String]) -> String {
    let mut words = vec![
        format!("DACC_EXECUTOR={PROFILE}"),
        "cargo".to_owned(),
        "dacc".to_owned(),
        "work".to_owned(),
        "done".to_owned(),
        WORK.to_owned(),
        "-m".to_owned(),
        quote(subject),
        "--trailer".to_owned(),
        quote("Dacc-Loosen: the first grant of rights and the approved boundary of the project"),
        "--".to_owned(),
    ];
    words.extend(paths.iter().map(|path| quote(path)));
    words.join(" ")
}

/// Вложенное дерево путей: имя — ветка или лист, `~` у изменённого, `+` у созданного.
#[derive(Default)]
struct Node {
    children: BTreeMap<String, Node>,
    mark: Option<char>,
}

fn insert(node: &mut Node, parts: &[&str], mark: char) {
    match parts.split_first() {
        None => {}
        Some((name, [])) => {
            node.children.entry((*name).to_owned()).or_default().mark = Some(mark);
        }
        Some((name, rest)) => insert(
            node.children.entry((*name).to_owned()).or_default(),
            rest,
            mark,
        ),
    }
}

fn render(node: &Node, prefix: &str, out: &mut String) {
    let last = node.children.len().saturating_sub(1);
    for (at, (name, child)) in node.children.iter().enumerate() {
        let (branch, next) = if at == last {
            ("└── ", "    ")
        } else {
            ("├── ", "│   ")
        };
        let mark = child.mark.map_or(String::new(), |mark| format!("{mark} "));
        out.push_str(&format!("{prefix}{branch}{mark}{name}\n"));
        render(child, &format!("{prefix}{next}"), out);
    }
}

/// Дерево путей одним текстом: `+` создан, `~` изменён.
pub(super) fn tree(created: &[String], changed: &[String]) -> String {
    let mut root = Node::default();
    for (paths, mark) in [(created, '+'), (changed, '~')] {
        for path in paths {
            let parts: Vec<&str> = path.split('/').collect();
            insert(&mut root, &parts, mark);
        }
    }
    let mut out = String::from(".\n");
    render(&root, "", &mut out);
    out
}

impl Done {
    /// Человеческий вид ответа без вердикта.
    pub(super) fn text(&self) -> String {
        let mut out = String::new();
        if self.dry_run {
            out.push_str("dry run: the paths below are named and nothing is written\n");
        }
        out.push_str(&format!(
            "registry: {}/ is a member of the workspace of Cargo.toml (+ created, ~ changed)\n",
            self.doc
        ));
        out.push_str(&tree(&self.created, &self.changed));
        for note in &self.notes {
            out.push_str(&format!("note: {note}\n"));
        }
        out.push_str(&format!(
            "next, land the first work and then install the hooks:\n  {}\n  {HOOKS}\n",
            self.land
        ));
        out
    }

    /// Поле `data.init` машинного ответа.
    pub(super) fn json(&self) -> String {
        let list = |items: &[String]| {
            let items: Vec<String> = items.iter().map(|item| string(item)).collect();
            format!("[{}]", items.join(","))
        };
        format!(
            "{{\"dry_run\":{},\"registry\":{},\"work\":{},\"profile\":{},\"created\":{},\"changed\":{},\"land\":{},\"hooks\":{},\"notes\":{}}}",
            self.dry_run,
            string(&self.doc),
            string(WORK),
            string(PROFILE),
            list(&self.created),
            list(&self.changed),
            string(&self.land),
            string(HOOKS),
            list(&self.notes)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Слово оболочки: безопасное — как есть, остальное — в кавычках, одинарная кавычка внутри
    /// закрывает и открывает строку.
    #[test]
    fn words_are_quoted_for_the_shell() {
        assert_eq!(quote("doc/adr-1.rs"), "doc/adr-1.rs");
        assert_eq!(quote("[CHORE](core): x"), "'[CHORE](core): x'");
        assert_eq!(quote("it's"), "'it'\\''s'");
        assert_eq!(quote(""), "''");
    }

    /// Команда приземления: профиль, работа, сообщение с трейлером ослабления и пути после `--`.
    #[test]
    fn the_land_command_names_the_profile_the_work_and_the_paths() {
        let command = land_command(
            "[CHORE](core): subject",
            &["Cargo.toml".to_owned(), "doc".to_owned()],
        );
        assert!(command.starts_with("DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc -m '[CHORE](core): subject' --trailer 'Dacc-Loosen: "), "{command}");
        assert!(command.ends_with(" -- Cargo.toml doc"), "{command}");
    }

    /// Дерево: ветки вложены, метки у листьев, порядок по имени.
    #[test]
    fn the_tree_nests_the_paths_and_marks_them() {
        let text = tree(
            &[
                "dacc.toml".to_owned(),
                "doc/adr/a.rs".to_owned(),
                "doc/lib.rs".to_owned(),
            ],
            &["Cargo.toml".to_owned()],
        );
        assert_eq!(
            text,
            ".\n├── ~ Cargo.toml\n├── + dacc.toml\n└── doc\n    ├── adr\n    │   └── + a.rs\n    └── + lib.rs\n"
        );
    }
}
