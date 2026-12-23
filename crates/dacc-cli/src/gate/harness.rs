//! Цели `harness = false` перед шагом тестов (работа w-nextest-harness-silent, запись
//! l-nextest-harness-silent): nextest опрашивает цель через `--list --format terse`, и цель с
//! собственным `main`, что молча возвращается, он читает как бинарь без тестов и не запускает вовсе,
//! поэтому упавшая как тест она даёт зелёный шаг. Цель, не отвечающую на опрос, ни манифест, ни
//! `cargo metadata` отличить заранее не дают, и калитка отказывает по самому признаку: цель с
//! `harness = false` в манифесте члена, не названная в ключе `harness_false_targets`, — отказ шага
//! тестов с именем цели и двумя выходами (научить цель `--list` и назвать её, либо `gate_command`).
//! Названная цель, что всё же молчит, не запускается: границу называет запись ограничения, и ловит
//! её пол `tests_floor`, только если её тесты уже входили в число.
//!
//! Метаданные cargo поля `harness` у цели не несут, поэтому читается манифест каждого члена — тем
//! же построчным разбором таблиц, что у снимка рабочего пространства ([`crate::workspace::tables`]).
//! Автообнаруженные цели (`tests/*.rs`, `benches/*.rs`) без таблицы в манифесте идут с `harness`
//! по умолчанию и здесь не видны.

use crate::config::TARGET_KINDS as KINDS;
use crate::workspace::{self, tables};
use std::fs;
use std::path::Path;

/// Цель `harness = false`: член, вид таблицы и имя цели.
#[derive(Debug, PartialEq, Eq)]
struct NoHarness {
    member: String,
    kind: &'static str,
    name: String,
}

impl NoHarness {
    /// Имя цели в ключе при неоднозначности: `член/цель`.
    fn id(&self) -> String {
        format!("{}/{}", self.member, self.name)
    }

    /// Самое узкое имя цели в ключе: `член/вид/цель`; у одноимённых целей одного члена разный вид.
    fn exact(&self) -> String {
        format!("{}/{}/{}", self.member, self.kind, self.name)
    }

    /// Цель в тексте отказа: `член/цель (вид)`.
    fn label(&self) -> String {
        format!("{} ({})", self.id(), self.kind)
    }

    /// Упомянута ли цель в слове ключа: именем цели, `член/цель` или `член/вид/цель`. Хватит ли
    /// слова, решает [`judge`]: оно допустимо, только если ему подходит одна цель рабочего
    /// пространства.
    fn is_named_by(&self, key: &str) -> bool {
        key == self.name || key == self.id() || key == self.exact()
    }
}

/// Значение строки TOML без кавычек; не строка — `None`.
fn string(value: &str) -> Option<&str> {
    let inner = value.strip_prefix(['"', '\''])?;
    inner.strip_suffix(['"', '\''])
}

/// Цели `harness = false` манифеста члена `member`. Имя цели — ключ `name`; у `[lib]` без него —
/// имя пакета. Упоминание `harness = false` вне таблицы цели (точечный ключ `lib.harness`,
/// встроенная таблица) помечает манифест нечитаемым: цель, которую разбор не видит, не должна
/// пройти молча.
fn scan(manifest: &str, member: &str) -> (Vec<NoHarness>, bool) {
    let (mut targets, mut unread) = (Vec::new(), false);
    for (section, pairs) in tables(manifest) {
        let kind = KINDS.iter().find(|kind| **kind == section);
        let mentions = |key: &str, value: &str| {
            let squeezed: String = value.chars().filter(|c| !c.is_whitespace()).collect();
            (key.ends_with("harness") && value == "false") || squeezed.contains("harness=false")
        };
        let own = pairs
            .iter()
            .any(|(key, value)| kind.is_some() && key == "harness" && value == "false");
        let stray = pairs
            .iter()
            .any(|(key, value)| mentions(key, value) && !(kind.is_some() && key == "harness"));
        unread |= stray;
        if let (Some(kind), true) = (kind, own) {
            let name = pairs
                .iter()
                .find(|(key, _)| key == "name")
                .and_then(|(_, value)| string(value))
                .unwrap_or(member);
            targets.push(NoHarness {
                member: member.to_owned(),
                kind,
                name: name.to_owned(),
            });
        }
    }
    (targets, unread)
}

/// Совет к ключу, которому подходят несколько целей `same`: самая узкая запись, что их различает, —
/// `член/цель`, если цели в разных членах, и `член/вид/цель`, если среди них есть одноимённые цели
/// одного члена.
fn narrowest(same: &[&NoHarness]) -> String {
    let ids: Vec<String> = same.iter().map(|target| target.id()).collect();
    if ids
        .iter()
        .all(|id| ids.iter().filter(|other| *other == id).count() == 1)
    {
        format!("write member/target ({})", ids.join(" "))
    } else {
        let exact: Vec<String> = same.iter().map(|target| target.exact()).collect();
        format!("write member/kind/target ({})", exact.join(" "))
    }
}

/// Вердикт о найденных целях и ключе `named`: текст отказа — цели без имени, голые имена, что
/// носят несколько целей, имена без цели и манифесты, чьи цели разбор не прочитал; `Ok` — всё
/// названо и ничего лишнего.
fn judge(found: &[NoHarness], unread: &[String], named: &[String]) -> Result<(), String> {
    let mut problems = Vec::new();
    let loud: Vec<String> = found
        .iter()
        .filter(|target| !named.iter().any(|key| target.is_named_by(key)))
        .map(NoHarness::label)
        .collect();
    if !loud.is_empty() {
        problems.push(format!(
            "harness = false target not named in harness_false_targets: {}; nextest does not run a target that is silent on --list, so teach it to answer --list (libtest-mimic and criterion do) and name it in the key, or set gate_command",
            loud.join(", ")
        ));
    }
    let shared: Vec<String> = named
        .iter()
        .filter_map(|key| {
            let same: Vec<&NoHarness> = found
                .iter()
                .filter(|target| target.is_named_by(key))
                .collect();
            (same.len() > 1).then(|| {
                let labels: Vec<String> = same.iter().map(|target| target.label()).collect();
                format!(
                    "`{key}` names {} targets ({}): {}",
                    same.len(),
                    labels.join(", "),
                    narrowest(&same)
                )
            })
        })
        .collect();
    if !shared.is_empty() {
        problems.push(format!(
            "harness_false_targets: {}; a name must match exactly one target, so that a target of the same name added later is not allowed without a word",
            shared.join("; ")
        ));
    }
    let stale: Vec<String> = named
        .iter()
        .filter(|key| !found.iter().any(|target| target.is_named_by(key)))
        .map(|key| format!("`{key}`"))
        .collect();
    if !stale.is_empty() {
        problems.push(format!(
            "harness_false_targets names {} with no harness = false target in the workspace: remove the name, which would allow a returning target without a word",
            stale.join(", ")
        ));
    }
    if !unread.is_empty() {
        problems.push(format!(
            "{} mention harness = false outside a [lib], [[bin]], [[test]], [[bench]] or [[example]] table, a form this check does not read: write the target as such a table, or set gate_command",
            unread.join(", ")
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}

/// Сверка целей `harness = false` всех членов рабочего пространства в `tree` с ключом `named`.
/// Ошибка — текст отказа шага тестов. Члены берутся из `cargo metadata`, как у снимка и яруса записей.
pub(super) fn check(tree: &Path, named: &[String]) -> Result<(), String> {
    let metadata = workspace::metadata(tree).map_err(|why| {
        format!("harness = false targets not checked, the workspace is unreadable: {why}")
    })?;
    let (mut targets, mut unread) = (Vec::new(), Vec::new());
    for package in workspace::list(&metadata, "packages")? {
        let member = workspace::text(package, "name")?;
        let path = Path::new(workspace::text(package, "manifest_path")?);
        let manifest =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let (declared, stray) = scan(&manifest, member);
        targets.extend(declared);
        if stray {
            unread.push(format!("the manifest of {member}"));
        }
    }
    judge(&targets, &unread, named)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_table_gives_its_target_and_the_default_harness_gives_none() {
        let manifest = "[package]\nname = \"p\"\n\n[lib]\nharness = false\n\n[[bin]]\nname = \"b\"\nharness = false\n\n[[test]]\nname = \"keep\"\n\n[[test]]\nname = \"t\" # custom\nharness = false\n\n[[bench]]\nharness = false\nname = 'x'\n\n[[example]]\nname = \"e\"\nharness = false\n\n[[test]]\nname = \"on\"\nharness = true\n";
        let (found, unread) = scan(manifest, "p");
        let names: Vec<(&str, &str)> = found
            .iter()
            .map(|target| (target.kind, target.name.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("lib", "p"),
                ("bin", "b"),
                ("test", "t"),
                ("bench", "x"),
                ("example", "e")
            ]
        );
        assert!(!unread);
    }

    #[test]
    fn a_form_the_scan_does_not_read_marks_the_manifest_unread() {
        for manifest in [
            "[package]\nname = \"p\"\nlib.harness = false\n",
            "[package]\nname = \"p\"\ntest = [{ name = \"t\", harness = false }]\n",
            "[package]\nname = \"p\"\nharness = false\n",
        ] {
            assert!(scan(manifest, "p").1, "{manifest}");
        }
        assert!(!scan("[package]\nname = \"p\"\n[lib]\nharness = true\n", "p").1);
        // Другое `= false` манифеста не метит его нечитаемым: ни ключ не про harness, ни значение.
        let plain = "[package]\nname = \"p\"\npublish = false\n\n[[test]]\nname = \"t\"\ntest = false\ndoctest = false\n";
        assert!(!scan(plain, "p").1, "{plain}");
    }

    /// Цели `harness = false` по тройкам (член, вид таблицы, имя цели).
    fn found(kinds: &[(&str, &str, &str)]) -> Vec<NoHarness> {
        kinds
            .iter()
            .flat_map(|(member, kind, name)| {
                scan(
                    &format!("[[{kind}]]\nname = \"{name}\"\nharness = false\n"),
                    member,
                )
                .0
            })
            .collect()
    }

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().copied().map(String::from).collect()
    }

    #[test]
    fn a_target_is_named_by_member_and_name_and_by_name_when_it_is_the_only_one() {
        let two = found(&[("a", "test", "t"), ("b", "bench", "t")]);
        assert_eq!(judge(&two, &[], &keys(&["a/t", "b/t"])), Ok(()));
        let text = judge(&two, &[], &keys(&["a/t"])).expect_err("b/t без имени");
        assert!(
            text.contains("b/t (bench)") && !text.contains("a/t"),
            "{text}"
        );
        for word in ["harness_false_targets", "--list", "gate_command"] {
            assert!(text.contains(word), "{word}: {text}");
        }
        let one = found(&[("a", "test", "t"), ("b", "bench", "solo")]);
        assert_eq!(judge(&one, &[], &keys(&["t", "solo"])), Ok(()));
        assert_eq!(judge(&one, &[], &keys(&["a/t", "solo"])), Ok(()));
    }

    #[test]
    fn a_bare_name_that_two_targets_carry_is_refused_with_the_number_and_the_targets() {
        let two = found(&[("a", "test", "t"), ("b", "bench", "t")]);
        let text = judge(&two, &[], &keys(&["t"])).expect_err("имя двух целей");
        for word in [
            "`t` names 2 targets (a/t (test), b/t (bench))",
            "write member/target",
        ] {
            assert!(text.contains(word), "{word}: {text}");
        }
        assert!(
            !text.contains("not named"),
            "цели названы, но неточно: {text}"
        );
        let text = judge(&two, &[], &keys(&["t", "a/t", "b/t"])).expect_err("голое имя лишнее");
        assert!(text.contains("`t` names 2 targets"), "{text}");
    }

    #[test]
    fn a_key_that_two_targets_of_one_member_match_is_refused_and_the_kind_tells_them_apart() {
        let same = found(&[("a", "test", "t"), ("a", "bench", "t")]);
        for key in ["a/t", "t"] {
            let text = judge(&same, &[], &keys(&[key])).expect_err(key);
            for word in [
                format!("`{key}` names 2 targets (a/t (test), a/t (bench))"),
                "write member/kind/target (a/test/t a/bench/t)".to_owned(),
            ] {
                assert!(text.contains(&word), "{word}: {text}");
            }
            assert!(!text.contains("not named"), "цели названы: {text}");
        }
        assert_eq!(judge(&same, &[], &keys(&["a/test/t", "a/bench/t"])), Ok(()));
        let text = judge(&same, &[], &keys(&["a/test/t"])).expect_err("бенч без имени");
        assert!(
            text.contains("not named") && text.contains("a/t (bench)"),
            "{text}"
        );
        assert!(!text.contains("a/t (test)"), "{text}");
        // Одноимённые цели разных членов различает `член/цель`, и совет к нему.
        let apart = found(&[("a", "test", "t"), ("b", "bench", "t")]);
        let text = judge(&apart, &[], &keys(&["t"])).expect_err("два члена");
        assert!(text.contains("write member/target (a/t b/t)"), "{text}");
        // Имя с видом, которому не отвечает цель, — лишнее.
        let text = judge(&same, &[], &keys(&["a/test/t", "a/bench/t", "a/bin/t"]))
            .expect_err("нет такой цели");
        assert!(
            text.contains("`a/bin/t`") && text.contains("no harness = false target"),
            "{text}"
        );
    }

    #[test]
    fn a_name_without_a_target_and_an_unread_manifest_are_refused() {
        let text = judge(&[], &[], &["gone".to_owned()]).expect_err("имя без цели");
        assert!(text.contains("`gone`"), "{text}");
        let text = judge(&[], &["the manifest of p".to_owned()], &[]).expect_err("не прочитан");
        assert!(text.contains("the manifest of p"), "{text}");
        assert_eq!(judge(&[], &[], &[]), Ok(()));
    }
}
