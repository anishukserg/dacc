//! Снимок рабочего пространства (решение 56, работа w-workspace-snapshot):
//! `doc/workspace.tsv` — члены, наследование линтов, build-скрипт, внутренние
//! зависимости с их видом и сторонние прямые зависимости с видом и источником. Наблюдение отделено от суда: здесь только
//! наблюдение, а судит компилятор в реестровом крейте, куда скан превращает
//! снимок в константы.
//!
//! Источники — `cargo metadata --no-deps --offline` (имена, каталоги, цели,
//! зависимости) и текст манифеста каждого члена (то, чего метаданные не несут:
//! откуда взяты линты). Манифест читается строками, без разбора TOML: нужны три
//! факта, и ни один не требует значений.
//!
//! Формат строки — раздел 8 технического проекта правил о форме дерева:
//!
//! ```text
//! <имя>\t<каталог>\t<корень цели>\tlints=<workspace|own|none>\tbuild=<yes|no>\tdeps=<зависимости через запятую>\text=<сторонние через запятую>\tpublish=<yes|no>
//! ```
//!
//! Зависимость — `<имя>:<вид>`, вид — `normal`, `build` или `dev` (решение 68,
//! работа w-snapshot-dep-kinds): граф судится по видам, и зависимость `dev`
//! не цикл сборки. Зависимость в нескольких видах — по записи на вид; порядок
//! записей — имя, затем `normal`, `build`, `dev`. В `deps=` входят зависимости
//! от членов этого же рабочего пространства. В `ext=` — сторонние прямые
//! зависимости любого вида (ADR-2026-082, работа w-component-direct-deps):
//! `<имя>:<вид>:<источник>`, источник — `registry`, `git` или `path` (путь вне
//! членов), по полю `source` метаданных; полноту записей `third_party!` судит
//! скан. В `publish=` — публикуется ли член (работа w-component-columns): поле `publish` пакета
//! в метаданных, `null` и непустой список реестров — `yes`, пустой список (`publish = false`) —
//! `no`; по нему скан вычисляет «в продукте» записей `third_party!`. Обход зависимостей один на
//! снимок и ярус записей калитки ([`crate::workspace_deps`]). Формат объясняет и заголовок самого
//! файла.
//!
//! Снимок прежнего формата — зависимости без вида, строка без `ext=` или без `publish=`,
//! заголовок в одну строку — этот модуль не разбирает: свежесть сверяется текстом, и такой
//! снимок просто устарел, а лечит его `cargo dacc emit workspace`.

use crate::config::Config;
use crate::json_read::{self, Value};
use crate::layout;
use crate::workspace_deps::dependencies;
use dacc_scan::{Kind, SourceClass};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Имя файла снимка в каталоге реестра.
pub const FILE: &str = "workspace.tsv";

/// Путь снимка в дереве: каталог реестра из настройки этого дерева.
pub fn path(tree: &Path, config: &Config) -> PathBuf {
    tree.join(&config.doc).join(FILE)
}

/// Заголовок снимка: пометка о порождении и описание формата. Строки с `#`
/// читатели пропускают.
const HEADER: &str = "# порождено cargo dacc emit workspace — не править\n\
# поля через табуляцию: имя, каталог, корень цели, lints=<workspace|own|none>, build=<yes|no>, deps=<список>, ext=<список>, publish=<yes|no>\n\
# deps= — зависимости от членов этого же пространства через запятую, каждая <имя>:<вид>; вид — normal, build или dev\n\
# ext= — сторонние прямые зависимости любого вида через запятую, каждая <имя>:<вид>:<источник>; источник — registry, git или path\n\
# зависимость, объявленная в нескольких видах, — по записи на вид; порядок: имя, затем normal, build, dev\n\
# publish= — публикуется ли член: no при publish = false в Cargo.toml, иначе yes; по нему скан вычисляет, входит ли сторонний пакет в продукт\n";

/// Член рабочего пространства, как он попадает в снимок.
struct Member {
    name: String,
    dir: String,
    root: String,
    lints: &'static str,
    build: bool,
    /// Зависимости от членов этого же пространства (без источника).
    deps: Vec<Entry>,
    /// Сторонние прямые зависимости любого вида (с источником).
    ext: Vec<Entry>,
    /// Публикуется ли член: `publish` метаданных — `null` (ключа нет) или непустой список;
    /// пустой список `[]` (`publish = false`) — нет.
    publish: bool,
}

/// Зависимость в снимке: имя, вид и, у сторонней, источник. Порядок кортежа — порядок записей.
type Entry = (String, Kind, Option<SourceClass>);

/// Текст снимка для рабочего пространства в `tree`. Ошибка — причина, по
/// которой наблюдение не удалось: нет манифеста, cargo отказал, вывод не
/// разобран.
pub fn render(tree: &Path) -> Result<String, String> {
    Ok(table(&members(&metadata(tree)?)?))
}

/// Метаданные рабочего пространства в `tree`: `cargo metadata --no-deps
/// --offline` в чистом окружении калитки. Их читают снимок и ярус записей
/// калитки (замыкание зависимых реестра). Ошибка — причина, по которой
/// наблюдение не удалось.
pub(crate) fn metadata(tree: &Path) -> Result<Value, String> {
    let manifest = tree.join(layout::MANIFEST);
    if !manifest.is_file() {
        return Err("no Cargo.toml in the tree".to_owned());
    }
    // Чистое окружение калитки; сеть не нужна: зависимости не разрешаются.
    let output = crate::gate::tree_command("cargo", tree)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .map_err(|error| format!("cargo metadata did not start: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(5).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(format!("cargo metadata failed: {}", tail.join(" | ")));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "cargo metadata printed non-UTF-8 text".to_owned())?;
    json_read::parse(&text)
}

/// Строки снимка.
fn table(members: &[Member]) -> String {
    let mut out = String::from(HEADER);
    for member in members {
        out.push_str(&format!(
            "{}\t{}\t{}\tlints={}\tbuild={}\tdeps={}\text={}\tpublish={}\n",
            member.name,
            member.dir,
            member.root,
            member.lints,
            if member.build { "yes" } else { "no" },
            deps_field(&member.deps),
            deps_field(&member.ext),
            if member.publish { "yes" } else { "no" }
        ));
    }
    out
}

/// Записи `имя:вид` (у сторонней — `имя:вид:источник`) через запятую; порядок и уникальность — на
/// вызывающем.
fn deps_field(deps: &[Entry]) -> String {
    let entries: Vec<String> = deps
        .iter()
        .map(|(name, kind, source)| {
            let source = source.map_or_else(String::new, |source| format!(":{}", source.name()));
            format!("{name}:{}{source}", kind.name())
        })
        .collect();
    entries.join(",")
}

/// Поле `key` значения, прочитанное `read`; нет или другого вида (`kind`) — отказ с именем
/// инструмента `tool`, вида и поля.
pub(crate) fn required<'a, T>(
    tool: &str,
    value: &'a Value,
    key: &str,
    kind: &str,
    read: impl Fn(&'a Value) -> Option<T>,
) -> Result<T, String> {
    value
        .get(key)
        .and_then(read)
        .ok_or_else(|| format!("{tool}: no {kind} `{key}`"))
}

pub(crate) fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    required("cargo metadata", value, key, "string", Value::as_str)
}

pub(crate) fn list<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    required("cargo metadata", value, key, "array", Value::as_array)
}

/// Путь `path` от `base` со знаком `/`; `.` для самого `base`.
fn relative(base: &Path, path: &Path) -> Result<String, String> {
    let rest = path
        .strip_prefix(base)
        .map_err(|_| format!("{} is outside {}", path.display(), base.display()))?;
    let parts: Vec<String> = rest
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            Component::Prefix(_)
            | Component::RootDir
            | Component::CurDir
            | Component::ParentDir => None,
        })
        .collect();
    Ok(if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    })
}

/// Члены из метаданных, по порядку каталогов.
fn members(metadata: &Value) -> Result<Vec<Member>, String> {
    let root = Path::new(text(metadata, "workspace_root")?);
    let packages = list(metadata, "packages")?;
    let mut names = Vec::new();
    for package in packages {
        names.push(text(package, "name")?);
    }
    let mut out = Vec::new();
    for package in packages {
        let name = text(package, "name")?;
        let manifest = Path::new(text(package, "manifest_path")?);
        let dir = manifest
            .parent()
            .ok_or_else(|| format!("{name}: the manifest has no directory"))?;
        let manifest_text = fs::read_to_string(manifest)
            .map_err(|error| format!("{}: {error}", manifest.display()))?;
        let (mut deps, mut ext) = (Vec::new(), Vec::new());
        for dependency in dependencies(package)? {
            // Путевая зависимость от члена того же пространства; остальные — сторонние.
            let local = dependency.source == SourceClass::Path && names.contains(&dependency.name);
            let entry = (
                dependency.name.to_owned(),
                dependency.kind,
                (!local).then_some(dependency.source),
            );
            let list = if local { &mut deps } else { &mut ext };
            if !list.contains(&entry) {
                list.push(entry);
            }
        }
        deps.sort();
        ext.sort();
        out.push(Member {
            name: name.to_owned(),
            dir: relative(root, dir)?,
            root: target_root(package, dir)?,
            lints: lints_of(&manifest_text),
            build: has_build_script(&manifest_text, dir),
            deps,
            ext,
            publish: publishable(package)?,
        });
    }
    out.sort_by(|a, b| a.dir.cmp(&b.dir).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// Публикуется ли пакет: `publish` метаданных — `null` (любой реестр) или список реестров, и пустой
/// список — `publish = false`. Манифесты не читаются: второго источника у признака нет.
fn publishable(package: &Value) -> Result<bool, String> {
    match package.get("publish") {
        None | Some(Value::Null) => Ok(true),
        Some(Value::Array(registries)) => Ok(!registries.is_empty()),
        Some(_) => Err("cargo metadata: `publish` is neither null nor an array".to_owned()),
    }
}

/// Корневой файл цели от каталога пакета: библиотека, иначе первый бинарь;
/// у пакета без обеих — `-`.
fn target_root(package: &Value, dir: &Path) -> Result<String, String> {
    const LIBRARY: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];
    let mut library = None;
    let mut binary = None;
    for target in list(package, "targets")? {
        let kinds: Vec<&str> = list(target, "kind")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let src = Path::new(text(target, "src_path")?);
        if library.is_none() && kinds.iter().any(|kind| LIBRARY.contains(kind)) {
            library = Some(src);
        } else if binary.is_none() && kinds.contains(&"bin") {
            binary = Some(src);
        }
    }
    library
        .or(binary)
        .map_or_else(|| Ok("-".to_owned()), |src| relative(dir, src))
}

/// Заголовок таблицы без скобок и пробелов: `[lints.rust]` — `lints.rust`.
pub(crate) fn header(line: &str) -> Option<String> {
    let inner = line.strip_prefix('[')?;
    let inner = inner.strip_prefix('[').unwrap_or(inner);
    let end = inner.find(']')?;
    Some(
        inner[..end]
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect(),
    )
}

/// Строка без комментария: `#` вне кавычек начинает его.
pub(crate) fn code_part(line: &str) -> &str {
    let mut quote = None;
    for (at, symbol) in line.char_indices() {
        match (quote, symbol) {
            (None, '"' | '\'') => quote = Some(symbol),
            (Some(open), _) if open == symbol => quote = None,
            (None, '#') => return &line[..at],
            _ => {}
        }
    }
    line
}

/// Таблицы манифеста по порядку: каждый заголовок открывает новую, и две таблицы `[[test]]` — две
/// записи. Ключи до первого заголовка и после заголовка без закрывающей скобки — в таблице с пустым
/// именем; пары — «ключ, значение», ключ без пробелов, значение обрезано.
pub(crate) fn tables(manifest: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out = Vec::new();
    let mut current = (String::new(), Vec::new());
    for raw in manifest.lines() {
        let line = code_part(raw).trim();
        if let Some(name) = header(line) {
            out.push(std::mem::replace(&mut current, (name, Vec::new())));
        } else if let Some((key, value)) = line.split_once('=') {
            let key: String = key.chars().filter(|c| !c.is_whitespace()).collect();
            current.1.push((key, value.trim().to_owned()));
        } else if line.starts_with('[') {
            // Заголовок без закрывающей скобки: таблица неизвестна.
            out.push(std::mem::take(&mut current));
        }
    }
    out.push(current);
    out
}

/// Пары «таблица, ключ, значение» манифеста; у ключа вне таблиц таблица пуста.
fn entries(manifest: &str) -> Vec<(String, String, String)> {
    tables(manifest)
        .into_iter()
        .flat_map(|(section, pairs)| {
            pairs
                .into_iter()
                .map(move |(key, value)| (section.clone(), key, value))
        })
        .collect()
}

/// Откуда члену линты: `workspace` — `[lints] workspace = true`; `own` —
/// собственная таблица `[lints.…]` или записи в `[lints]`; иначе `none`.
fn lints_of(manifest: &str) -> &'static str {
    let mut own = false;
    for (section, key, value) in entries(manifest) {
        let inherited = (section == "lints" && key == "workspace")
            || (section.is_empty() && key == "lints.workspace");
        if inherited && value == "true" {
            return "workspace";
        }
        own |= section.starts_with("lints.")
            || (section == "lints" && key != "workspace")
            || (section.is_empty() && key.starts_with("lints.") && key != "lints.workspace");
    }
    if own {
        "own"
    } else {
        "none"
    }
}

/// Есть ли у пакета build-скрипт: ключ `build` в `[package]` (кроме `false`)
/// либо файл `build.rs` рядом с манифестом, если ключ не отключает его.
fn has_build_script(manifest: &str, dir: &Path) -> bool {
    let key = entries(manifest)
        .into_iter()
        .find(|(section, key, _)| section == "package" && key == "build");
    match key {
        Some((_, _, value)) => value != "false",
        None => dir.join("build.rs").is_file(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lints_come_from_the_workspace_or_from_the_member() {
        let inherited = "[package]\nname = \"a\"\n\n[lints]\nworkspace = true # наследуются\n";
        assert_eq!(lints_of(inherited), "workspace");
        assert_eq!(lints_of("lints.workspace = true\n[package]\n"), "workspace");
        assert_eq!(
            lints_of("[package]\n[lints.rust]\nunsafe_code = \"forbid\"\n"),
            "own"
        );
        assert_eq!(lints_of("[lints]\nrust.unsafe_code = \"forbid\"\n"), "own");
        assert_eq!(lints_of("[package]\nname = \"a\"\n"), "none");
        // Таблица рабочего пространства — не линты члена.
        assert_eq!(
            lints_of("[workspace.lints.rust]\nunsafe_code = \"forbid\"\n"),
            "none"
        );
        // Выключенное наследование не наследование.
        assert_eq!(lints_of("[lints]\nworkspace = false\n"), "none");
    }

    #[test]
    fn a_build_key_or_a_build_file_is_a_build_script() {
        let dir = Path::new("/nonexistent-dacc-dir");
        assert!(has_build_script("[package]\nbuild = \"gen.rs\"\n", dir));
        assert!(!has_build_script("[package]\nbuild = false\n", dir));
        assert!(!has_build_script("[package]\nname = \"a\"\n", dir));
        // Ключ `build` в чужой таблице — не build-скрипт пакета.
        assert!(!has_build_script("[profile.dev]\nbuild = 1\n", dir));
    }

    #[test]
    fn comments_do_not_hide_or_invent_keys() {
        assert_eq!(code_part("a = \"x # y\" # z"), "a = \"x # y\" ");
        assert_eq!(code_part("# build = \"x\""), "");
        assert_eq!(
            header("[ lints . rust ] # t").as_deref(),
            Some("lints.rust")
        );
        assert_eq!(header("[[bin]]").as_deref(), Some("bin"));
        assert_eq!(header("name = 1"), None);
    }

    #[test]
    fn entries_are_ordered_by_name_then_normal_build_dev() {
        let mut deps = vec![
            ("b".to_owned(), Kind::Dev, None),
            ("a".to_owned(), Kind::Dev, None),
            ("a".to_owned(), Kind::Normal, None),
            ("a".to_owned(), Kind::Build, None),
        ];
        deps.sort();
        assert_eq!(deps_field(&deps), "a:normal,a:build,a:dev,b:dev");
        assert_eq!(deps_field(&[]), "");
        // Сторонняя запись несёт источник третьим полем.
        let ext = [
            ("syn".to_owned(), Kind::Build, Some(SourceClass::Registry)),
            ("tool".to_owned(), Kind::Normal, Some(SourceClass::Git)),
        ];
        assert_eq!(deps_field(&ext), "syn:build:registry,tool:normal:git");
    }

    #[test]
    fn paths_are_relative_with_slashes() {
        let base = Path::new("/w");
        assert_eq!(
            relative(base, Path::new("/w/crates/a")).unwrap(),
            "crates/a"
        );
        assert_eq!(relative(base, Path::new("/w")).unwrap(), ".");
        relative(base, Path::new("/other")).expect_err("путь вне базы принят");
    }

    #[test]
    fn an_unreadable_manifest_is_named_in_the_error() {
        let metadata = json_read::parse(
            r#"{"workspace_root": "/w", "packages": [
              {"name": "b", "manifest_path": "/w/b/Cargo.toml",
               "targets": [{"kind": ["bin"], "src_path": "/w/b/src/main.rs"}],
               "dependencies": []},
              {"name": "a", "manifest_path": "/w/a/Cargo.toml",
               "targets": [{"kind": ["bin"], "src_path": "/w/a/src/main.rs"},
                           {"kind": ["lib"], "src_path": "/w/a/src/lib.rs"}],
               "dependencies": [
                 {"name": "b", "source": null},
                 {"name": "b", "source": null},
                 {"name": "serde", "source": "registry+https://x"},
                 {"name": "c", "source": null}]}]}"#,
        )
        .unwrap();
        // Манифесты в /w не существуют: чтение падает с путём, а не молча.
        let error = members(&metadata).err().expect("манифеста нет");
        assert!(error.contains("/w/b/Cargo.toml"), "{error}");
    }

    /// У переименованной зависимости (`alias = { package = "serde" }`) в метаданных `name` — имя
    /// пакета, а переименование лежит отдельно в `rename`: в `ext=` и в сверке с `package` записи
    /// идёт имя пакета, а повтор той же зависимости под другим именем — одна запись.
    #[test]
    fn a_renamed_dependency_is_recorded_under_its_package_name() {
        let dir =
            std::env::temp_dir().join(format!("dacc-workspace-rename-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
        let metadata = json_read::parse(&format!(
            r#"{{"workspace_root": "{root}", "packages": [
              {{"name": "a", "manifest_path": "{root}/Cargo.toml",
               "targets": [{{"kind": ["lib"], "src_path": "{root}/src/lib.rs"}}],
               "dependencies": [
                 {{"name": "serde", "rename": "alias", "kind": null, "source": "registry+https://x"}},
                 {{"name": "serde", "rename": null, "kind": null, "source": "registry+https://x"}},
                 {{"name": "syn", "rename": "parser", "kind": "build", "source": "registry+https://x"}}]}}]}}"#,
            root = dir.display()
        ))
        .unwrap();
        let found = members(&metadata);
        fs::remove_dir_all(&dir).unwrap();
        let found = found.unwrap();
        assert_eq!(
            deps_field(&found[0].ext),
            "serde:normal:registry,syn:build:registry"
        );
    }

    #[test]
    fn a_target_root_prefers_the_library_over_a_binary() {
        let package = json_read::parse(
            r#"{"targets": [{"kind": ["bin"], "src_path": "/w/a/src/main.rs"},
                            {"kind": ["proc-macro"], "src_path": "/w/a/src/lib.rs"}]}"#,
        )
        .unwrap();
        assert_eq!(
            target_root(&package, Path::new("/w/a")).unwrap(),
            "src/lib.rs"
        );
        let none =
            json_read::parse(r#"{"targets": [{"kind": ["example"], "src_path": "/w/a/e.rs"}]}"#)
                .unwrap();
        assert_eq!(target_root(&none, Path::new("/w/a")).unwrap(), "-");
    }
}
