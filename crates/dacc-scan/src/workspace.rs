//! Снимок рабочего пространства (решение 56, работа w-workspace-snapshot):
//! `<registry_dir>/workspace.tsv`, который пишет `cargo dacc emit workspace`,
//! превращается в модуль `workspace` с константой `MemberRef` на каждого члена.
//!
//! Скан не наблюдает рабочее пространство сам — наблюдает команда, а скан читает
//! закоммиченный результат: сборка реестра не запускает вложенный cargo. Судит
//! компилятор: ссылка на член — путь к константе, и исчезнувший член не
//! резолвится.
//!
//! Модуль порождается всегда, а при отсутствии файла он пуст (`ALL` — пустой
//! список). Так включение в реестровый крейт безусловно и одинаково для всех
//! потребителей: условное включение зависело бы от состояния дерева на момент
//! сборки, а вердикт не должен зависеть от окружения.

use std::{fmt::Write as _, fs, path::Path};

use crate::workspace_ext::SourceClass;
use crate::ScanError;

/// Имя файла снимка в каталоге реестра.
pub(crate) const FILE: &str = "workspace.tsv";

/// Откуда у члена линты (поле `lints=`): `workspace`, `own` или `none`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lints {
    Workspace,
    Own,
    Absent,
}

impl Lints {
    /// Значение поля `lints=`; незнакомое значение — `None`.
    fn of(value: &str) -> Option<Lints> {
        match value {
            "workspace" => Some(Lints::Workspace),
            "own" => Some(Lints::Own),
            "none" => Some(Lints::Absent),
            _ => None,
        }
    }

    /// Вариант `dacc_work::Lints` в порождённом коде.
    pub(crate) fn variant(self) -> &'static str {
        match self {
            Lints::Workspace => "Workspace",
            Lints::Own => "Own",
            Lints::Absent => "Absent",
        }
    }

    /// Значение в снимке, как его видит человек в сообщении.
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Lints::Workspace => "workspace",
            Lints::Own => "own",
            Lints::Absent => "none",
        }
    }
}

/// Вид зависимости (решение 68): обычная, build и dev.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Normal,
    Build,
    Dev,
}

impl Kind {
    /// Вид по записи снимка; незнакомый — `None`.
    fn of(name: &str) -> Option<Kind> {
        match name {
            "normal" => Some(Kind::Normal),
            "build" => Some(Kind::Build),
            "dev" => Some(Kind::Dev),
            _ => None,
        }
    }

    /// Вариант `dacc_work::DepKind` в порождённом коде.
    pub(crate) fn variant(self) -> &'static str {
        match self {
            Kind::Normal => "Normal",
            Kind::Build => "Build",
            Kind::Dev => "Dev",
        }
    }

    /// Имя вида в снимке, как его видит человек в сообщении.
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Kind::Normal => "normal",
            Kind::Build => "build",
            Kind::Dev => "dev",
        }
    }
}

/// Зависимость члена: запись `имя:вид` — от другого члена этого же пространства (`deps=`) — или
/// `имя:вид:источник` — сторонняя прямая (`ext=`, источник назван).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Dep {
    pub(crate) name: String,
    pub(crate) kind: Kind,
    /// Источник у сторонней зависимости; у зависимости от члена его нет.
    pub(crate) source: Option<SourceClass>,
}

/// Член рабочего пространства из строки снимка.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    pub(crate) name: String,
    pub(crate) dir: String,
    pub(crate) lints: Lints,
    pub(crate) build: bool,
    pub(crate) deps: Vec<Dep>,
    /// Сторонние прямые зависимости любого вида.
    /// `None` — в снимке нет поля `ext=` (до 1.2.0): зависимости неизвестны.
    pub(crate) ext: Option<Vec<Dep>>,
    /// Публикуется ли член (поле `publish=`): `publish` пакета в `cargo metadata`, не `[]`.
    /// `None` — в снимке нет поля `publish=` (до 1.2.0): признак неизвестен.
    pub(crate) publish: Option<bool>,
}

impl Member {
    /// Манифест члена — путь от корня рабочего пространства: запись известного долга мер графа.
    pub(crate) fn manifest(&self) -> String {
        if self.dir == "." {
            "Cargo.toml".to_owned()
        } else {
            format!("{}/Cargo.toml", self.dir)
        }
    }
}

/// Почему не разобралось поле `deps=`.
enum DepsError {
    /// Негодная запись: пустая, без имени или с незнакомым видом.
    Malformed(String),
    /// Запись прежнего формата — имя без вида: снимок устарел.
    Legacy(String),
}

/// Поле `deps=` или `ext=` (`key` — его ключ): записи через запятую, каждая `имя:вид`, у `ext=` —
/// `имя:вид:источник`. Вид вне трёх, источник вне трёх, у `ext=` запись без источника, пустое имя и
/// пустая запись — негодная запись. Запись прежнего формата — имя без вида — это устаревший снимок,
/// а не негодный: граф судится по видам, подставить вид нечем, и отказ называет лечение. Негодная
/// запись называется раньше устаревшей.
fn deps_of(field: &str, key: &str) -> Result<Vec<Dep>, DepsError> {
    let list = field.strip_prefix(key).unwrap_or(field);
    if list.is_empty() {
        return Ok(Vec::new());
    }
    let sourced = key == "ext=";
    let (mut deps, mut legacy) = (Vec::new(), None);
    for entry in list.split(',') {
        if entry.is_empty() {
            return Err(DepsError::Malformed(format!("empty dependency in `{key}`")));
        }
        let Some((name, rest)) = entry.split_once(':') else {
            if sourced {
                return Err(DepsError::Malformed(format!(
                    "dependency `{entry}` of `{key}` has no kind and no source"
                )));
            }
            legacy.get_or_insert(entry);
            continue;
        };
        if name.is_empty() {
            return Err(DepsError::Malformed(format!(
                "dependency without a name in `{entry}`"
            )));
        }
        let (kind, source) = match (sourced, rest.split_once(':')) {
            (true, Some((kind, source))) => (kind, Some(source)),
            (true, None) => {
                return Err(DepsError::Malformed(format!(
                    "dependency `{name}` of `{key}` has no source (registry, git or path)"
                )));
            }
            (false, _) => (rest, None),
        };
        let Some(kind) = Kind::of(kind) else {
            return Err(DepsError::Malformed(format!(
                "unknown dependency kind `{kind}` for `{name}` (normal, build or dev)"
            )));
        };
        let source = match source {
            Some(text) => Some(SourceClass::from_name(text).ok_or_else(|| {
                DepsError::Malformed(format!(
                    "unknown source `{text}` for `{name}` (registry, git or path)"
                ))
            })?),
            None => None,
        };
        deps.push(Dep {
            name: name.to_owned(),
            kind,
            source,
        });
    }
    match legacy {
        Some(name) => Err(DepsError::Legacy(name.to_owned())),
        None => Ok(deps),
    }
}

/// Имя константы члена: имя пакета без дефисов. Допустимое имя пакета cargo
/// — буквы, цифры, `-` и `_`, не с цифры — даёт допустимый идентификатор;
/// ключевые слова cargo отвергает сам.
fn ident_of(name: &str) -> Result<String, String> {
    let valid = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(format!(
            "`{name}` is not a package name usable as a constant"
        ));
    }
    Ok(name.replace('-', "_"))
}

/// Поля `ext=` и `publish=` строки снимка 1.2.0: сторонние зависимости и признак публикации;
/// негодное поле — причина отказа.
fn since_1_2(ext: &str, publish: &str) -> Result<(Vec<Dep>, bool), String> {
    if !ext.starts_with("ext=") {
        return Err(format!("expected a `ext=` field, found `{ext}`"));
    }
    let ext = deps_of(ext, "ext=").map_err(|error| match error {
        DepsError::Malformed(detail) | DepsError::Legacy(detail) => detail,
    })?;
    let publish = match publish.strip_prefix("publish=") {
        Some("yes") => true,
        Some("no") => false,
        Some(other) => return Err(format!("unknown `publish=` value `{other}` (yes or no)")),
        None => return Err(format!("expected a `publish=` field, found `{publish}`")),
    };
    Ok((ext, publish))
}

/// Разбор текста снимка. Строка — восемь (или шесть, до 1.2.0) полей через табуляцию: имя, каталог,
/// корень цели и пять полей `ключ=значение`: `lints=` (`workspace`, `own`, `none`), `build=`
/// (`yes`, `no`), `deps=` с зависимостями от членов и их видом (`имя:вид`), `ext=` со сторонними
/// прямыми зависимостями, их видом и источником (`имя:вид:источник`) и `publish=` (`yes`, `no`);
/// комментарии `#` и пустые строки пропускаются. Неверная форма, незнакомое значение, два члена с
/// одной константой, зависимость без вида и негодное `ext=` — отказ. Строка из шести полей (снимок
/// до 1.2.0, без `ext=` и `publish=`) читается: сторонние зависимости и публикация в ней
/// неизвестны, и устаревшим её называет только проверка записей `third_party!`.
pub(crate) fn parse(text: &str, file: &str) -> Result<Vec<Member>, ScanError> {
    let mut members: Vec<Member> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let at = |detail: String| ScanError::parse(file, format!("line {}: {detail}", number + 1));
        let fields: Vec<&str> = line.split('\t').collect();
        // Шесть полей — снимок до `ext=` и `publish=`: он читается, а оба у члена неизвестны.
        let ([name, dir, _root, lints, build, deps], later) = match fields[..] {
            [name, dir, root, lints, build, deps, ext, publish] => {
                ([name, dir, root, lints, build, deps], Some((ext, publish)))
            }
            [name, dir, root, lints, build, deps] => ([name, dir, root, lints, build, deps], None),
            _ => {
                return Err(at(format!(
                    "expected six or eight tab-separated fields, found {}",
                    fields.len()
                )));
            }
        };
        for (field, key) in [(lints, "lints="), (build, "build="), (deps, "deps=")] {
            if !field.starts_with(key) {
                return Err(at(format!("expected a `{key}` field, found `{field}`")));
            }
        }
        let lints = lints.strip_prefix("lints=").unwrap_or(lints);
        let lints = Lints::of(lints).ok_or_else(|| {
            at(format!(
                "unknown `lints=` value `{lints}` (workspace, own or none)"
            ))
        })?;
        let build = match build.strip_prefix("build=").unwrap_or(build) {
            "yes" => true,
            "no" => false,
            other => {
                return Err(at(format!("unknown `build=` value `{other}` (yes or no)")));
            }
        };
        let stale = |detail: String| ScanError::StaleSnapshot {
            file: file.to_owned(),
            detail: format!(
                "line {}: {detail}, the snapshot is of the old format",
                number + 1
            ),
        };
        let deps = match deps_of(deps, "deps=") {
            Ok(deps) => deps,
            Err(DepsError::Malformed(detail)) => return Err(at(detail)),
            Err(DepsError::Legacy(dependency)) => {
                return Err(stale(format!("the dependency `{dependency}` has no kind")));
            }
        };
        let (ext, publish) = match later {
            None => (None, None),
            Some((ext, publish)) => {
                let (ext, publish) = since_1_2(ext, publish).map_err(at)?;
                (Some(ext), Some(publish))
            }
        };
        let ident = ident_of(name).map_err(at)?;
        if ident == "ALL" {
            return Err(at(
                "the package name collides with the constant ALL".to_owned()
            ));
        }
        if let Some(other) = members
            .iter()
            .find(|member| ident_of(&member.name).as_deref() == Ok(ident.as_str()))
        {
            return Err(at(format!(
                "`{name}` and `{}` give the same constant `{ident}`",
                other.name
            )));
        }
        members.push(Member {
            name: name.to_owned(),
            dir: dir.to_owned(),
            lints,
            build,
            deps,
            ext,
            publish,
        });
    }
    Ok(members)
}

/// Модуль `workspace` по членам снимка.
pub(crate) fn emit_members(members: &[Member]) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    out.push_str(
        "/// Members of the cargo workspace: a path to a constant instead of a name.\n#[allow(non_upper_case_globals, unused_imports)]\npub mod workspace {\n    use dacc_core::MemberRef;\n",
    );
    for member in members {
        // Имя уже проверено разбором.
        let ident = member.name.replace('-', "_");
        let _ = writeln!(
            out,
            "    /// The workspace member {name} ({dir}).\n    pub const {ident}: MemberRef = MemberRef::__from_scan({name:?});",
            name = member.name,
            dir = member.dir
        );
    }
    out.push_str("    /// All members of the workspace, in the order of the snapshot.\n    pub const ALL: &[MemberRef] = &[\n");
    for member in members {
        let _ = writeln!(out, "        {},", member.name.replace('-', "_"));
    }
    out.push_str("    ];\n}\n");
    out
}

/// Снимок каталога реестра: путь файла, как его видит скан, и члены; нет файла — `None`. Единое
/// место чтения: полнота компонентов, модуль `workspace` и меры графа судят один и тот же разбор.
pub(crate) fn read(registry_dir: &Path) -> Result<Option<(String, Vec<Member>)>, ScanError> {
    let path = registry_dir.join(FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let file = path.display().to_string();
    let text =
        fs::read_to_string(&path).map_err(|error| ScanError::Io(format!("{file}: {error}")))?;
    let members = parse(&text, &file)?;
    Ok(Some((file, members)))
}

/// Читает снимок каталога реестра и порождает модуль; нет файла — пустой модуль.
pub(crate) fn emit(registry_dir: &Path) -> Result<String, ScanError> {
    let members = read(registry_dir)?.map(|(_, members)| members);
    Ok(emit_members(&members.unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOT: &str = "# порождено cargo dacc emit workspace — не править\n\
        dacc-cli\tcrates/dacc-cli\tsrc/main.rs\tlints=workspace\tbuild=no\tdeps=dacc-core:normal,dacc-journal:dev\text=\tpublish=yes\n\
        dacc-doc\tdoc\tlib.rs\tlints=own\tbuild=yes\tdeps=\text=\tpublish=yes\n";

    #[test]
    fn members_become_constants_and_a_list() {
        let members = parse(SNAPSHOT, "workspace.tsv").unwrap();
        assert_eq!(members.len(), 2);
        let code = emit_members(&members);
        assert!(
            code.contains("pub const dacc_cli: MemberRef = MemberRef::__from_scan(\"dacc-cli\");"),
            "{code}"
        );
        assert!(code.contains("pub const dacc_doc: MemberRef"), "{code}");
        assert!(
            code.contains(
                "pub const ALL: &[MemberRef] = &[\n        dacc_cli,\n        dacc_doc,\n    ];"
            ),
            "{code}"
        );
        // Порождение обязано нести конструктор скана: положительный контроль
        // поиска обхода живёт на нём же.
        assert!(code.contains("__from_scan"), "{code}");
    }

    #[test]
    fn no_snapshot_gives_an_empty_module() {
        let code = emit_members(&[]);
        assert!(
            code.contains("pub const ALL: &[MemberRef] = &[\n    ];"),
            "{code}"
        );
        assert!(!code.contains("pub const dacc"), "{code}");
    }

    /// Члены хранят то, что судят меры графа: откуда линты, есть ли build-скрипт и зависимости
    /// с видом, в порядке снимка.
    #[test]
    fn members_carry_lints_build_script_and_typed_dependencies() {
        let members = parse(SNAPSHOT, "workspace.tsv").unwrap();
        let dep = |name: &str, kind| Dep {
            name: name.to_owned(),
            kind,
            source: None,
        };
        assert_eq!(members[0].lints, Lints::Workspace);
        assert!(!members[0].build);
        assert_eq!(
            members[0].deps,
            [
                dep("dacc-core", Kind::Normal),
                dep("dacc-journal", Kind::Dev)
            ]
        );
        assert_eq!(members[1].lints, Lints::Own);
        assert!(members[1].build);
        assert_eq!(members[1].deps, Vec::new());
        let both =
            "a\ta\ts\tlints=none\tbuild=no\tdeps=b:normal,b:build,b:dev\text=\tpublish=yes\n";
        let member = &parse(both, "workspace.tsv").unwrap()[0];
        assert_eq!(member.lints, Lints::Absent);
        assert_eq!(
            member.deps,
            [
                dep("b", Kind::Normal),
                dep("b", Kind::Build),
                dep("b", Kind::Dev)
            ]
        );
    }

    /// Манифест члена — путь от корня рабочего пространства: запись известного долга мер графа.
    #[test]
    fn the_manifest_of_a_member_is_a_path_from_the_workspace_root() {
        let line =
            |dir: &str| format!("a\t{dir}\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n");
        let manifest = |dir: &str| parse(&line(dir), "workspace.tsv").unwrap()[0].manifest();
        assert_eq!(manifest("crates/a"), "crates/a/Cargo.toml");
        assert_eq!(manifest("."), "Cargo.toml");
    }

    /// Снимок прежнего формата (зависимости без вида) больше не читается: вид нужен мерам графа,
    /// а подставить его нечем. Отказ — устаревший снимок с лечением `emit workspace`, до любой
    /// меры; он называет файл, строку и зависимость.
    #[test]
    fn a_snapshot_without_dependency_kinds_is_refused_with_the_fix() {
        let old = "# порождено cargo dacc emit workspace — не править\n\
            dacc-cli\tcrates/dacc-cli\tsrc/main.rs\tlints=workspace\tbuild=no\tdeps=dacc-core:normal,dacc-journal\n\
            dacc-doc\tdoc\tlib.rs\tlints=own\tbuild=yes\tdeps=\text=\tpublish=yes\n";
        let error = parse(old, "workspace.tsv").unwrap_err();
        assert!(
            matches!(error, ScanError::StaleSnapshot { .. }),
            "{error:?}"
        );
        let text = error.to_string();
        for needle in [
            "workspace.tsv",
            "line 2",
            "`dacc-journal` has no kind",
            "cargo dacc emit workspace",
        ] {
            assert!(text.contains(needle), "{needle}: {text}");
        }
        // Одна бескиновая запись в ряду видовых тоже отказ; пустой список по-прежнему верен.
        let line =
            |deps: &str| format!("a\ta\ts\tlints=own\tbuild=no\tdeps={deps}\text=\tpublish=yes\n");
        for deps in ["b", "b:normal,c", "c,b:dev"] {
            let error = parse(&line(deps), "workspace.tsv").unwrap_err();
            assert!(matches!(error, ScanError::StaleSnapshot { .. }), "{deps}");
        }
        parse(&line(""), "workspace.tsv").unwrap();
    }

    /// Значения `lints=` и `build=` закрыты: незнакомое значение — отказ, а не молчаливое «своё».
    #[test]
    fn lints_and_build_values_are_closed() {
        let line = |lints: &str, build: &str| {
            format!("a\ta\ts\tlints={lints}\tbuild={build}\tdeps=\text=\tpublish=yes\n")
        };
        for (lints, build) in [("workspace", "yes"), ("own", "no"), ("none", "no")] {
            assert!(
                parse(&line(lints, build), "workspace.tsv").is_ok(),
                "{lints}"
            );
        }
        for (lints, build, needle) in [
            ("inherited", "no", "unknown `lints=` value `inherited`"),
            ("", "no", "unknown `lints=` value ``"),
            ("own", "maybe", "unknown `build=` value `maybe`"),
            ("own", "", "unknown `build=` value ``"),
        ] {
            let error = parse(&line(lints, build), "workspace.tsv")
                .unwrap_err()
                .to_string();
            assert!(error.contains(needle), "{lints}/{build}: {error}");
            assert!(error.contains("line 1"), "{error}");
        }
    }

    #[test]
    fn dependency_kinds_are_normal_build_or_dev() {
        let line =
            |deps: &str| format!("a\ta\ts\tlints=own\tbuild=no\tdeps={deps}\text=\tpublish=yes\n");
        for deps in ["", "b:normal", "b:build,c:dev", "b:normal,b:dev"] {
            assert!(parse(&line(deps), "workspace.tsv").is_ok(), "{deps}");
        }
        for (deps, needle) in [
            ("b:peer", "unknown dependency kind `peer`"),
            ("b:", "unknown dependency kind ``"),
            (":dev", "dependency without a name"),
            ("b:dev:build", "unknown dependency kind `dev:build`"),
            ("b,,c", "empty dependency"),
            ("b:normal,", "empty dependency"),
        ] {
            let error = parse(&line(deps), "workspace.tsv").unwrap_err().to_string();
            assert!(error.contains(needle), "{deps}: {error}");
            assert!(error.contains("line 1"), "{deps}: {error}");
        }
    }

    #[test]
    fn malformed_snapshots_are_refused() {
        for (text, needle) in [
            ("a\tb\n", "six or eight tab-separated fields"),
            ("a\ta\ts\tx=1\tbuild=no\tdeps=\text=\tpublish=yes\n", "`lints=`"),
            (
                "a\ta\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n\n9a\ta\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n",
                "usable as a constant",
            ),
            (
                "a b\ta\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n",
                "usable as a constant",
            ),
            ("ALL\ta\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n", "collides"),
            (
                "a-b\ta\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\na_b\tb\ts\tlints=own\tbuild=no\tdeps=\text=\tpublish=yes\n",
                "same constant",
            ),
        ] {
            let error = parse(text, "workspace.tsv").unwrap_err().to_string();
            assert!(error.contains(needle), "{text:?}: {error}");
        }
    }
}
