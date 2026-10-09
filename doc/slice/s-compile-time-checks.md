# Проверки на этапе компиляции: форма, поведение, переход

Материал к срезу `s-compile-time-checks`: исходные данные для четырёх исследований
(`w-*-inquiry` этого среза). Получен на продукте-пилоте — Rust-workspace из 21 крейта и
примерно 1400 файлов исходников — 2026-10-09. Пометки: **[замер]** — выполнено и
воспроизводимо; **[вывод]** — рассуждение.

## 1. Мысль

Переносить на этап компиляции всё, что туда переносится, а CI оставить то, что непереносимо.
Граница проходит не по инструментам, а по тому, *что* судит правило:

| Что судит правило | Где ему место | Почему |
|---|---|---|
| **форму состояния** — устройство дерева: типы, связи, раскладку, размеры, ссылки документов | **компиляция** | компилятор видит одно состояние дерева целиком и судит его детерминированно |
| **поведение состояния** — что код делает при запуске | **исполнение**: тесты, санитайзеры, пробы | компиляция может потребовать, чтобы тест *существовал*, но не может знать, что он *проходит* |
| **переход** — что изменилось, кто изменил, в какую сторону | **точка интеграции** | компилятор не видит прошлого состояния и автора; «не ослаблять» требует сравнения «до» и «после» |

CI при этом не исчезает: он остаётся местом, где запускается код и судится изменение, а
правила формы живут в самом коде и срабатывают при каждой сборке у каждого автора.

## 2. Сколько проверок переносится **[вывод]**

Все 154 проверки продукта-пилота отнесены к одному классу — по тому, где правило может жить
принципиально. Тотальность сверена скриптом: 154 из 154.

| Класс | Проверок | Доля | Что это | Типичный пример |
|---|---|---|---|---|
| компилятор | 24 | 16 % | rustc, clippy или cargo умеют уже — нужна настройка, не код | «результат записи в журнал нельзя выбросить» → `#[must_use]` + `deny(unused_must_use)`; запрет прямого чтения окружения → clippy `disallowed-methods`; граф крейтов |
| макрос | 16 | 10 % | структура исходников, которую линт не видит | размер файла, запрет `mod.rs`, тестовый модуль в production-файле, число `pub mod` |
| тип | 11 | 7 % | нарушение делается невыразимым, но код нужно переделать | поле не `Option`, если `None` запрещён; системный вызов только через токен-способность |
| документ | 48 | 31 % | реестры, промпты, RFC, ссылки документ ↔ код — переносится, только если документ становится записью компилируемого реестра | якоря RFC ↔ код; YAML-реестр ↔ `enum`; статус RFC |
| исполнение | 21 | 14 % | тесты, санитайзеры, пробы, мутации, покрытие, внешние инструменты | набор тестов, ASan/TSan, мутационный корпус, `cargo-deny`, `rustfmt` |
| изменение | 17 | 11 % | дифф, коммит, автор, закрытие этапа, направление изменения | формат коммита, блобы в коммите, ревьюер ≠ автор, рост базлайна |
| налог скриптов | 17 | 11 % | мета-проверки, которые существуют только потому, что проверки — скрипты | shellcheck, «лживые шапки» скриптов, анти-вакуумный пол скрипта |

Итог: без переделки кода переносится 40 из 154 (26 %); с переделкой под типы — 51 (33 %);
с документами как кодом — 99 (64 %). Вне компиляции остаётся 38 (25 %): исполнение и переход.
17 мета-проверок (11 %) исчезают вместе со скриптами. Класс «документ» — крупнейший, и в
компиляцию его переносит именно DACC.

**Граница:** классификация — суждение одного автора по имени, описанию и охвату проверки, без
чтения кода каждой; доли относятся к одному продукту.

## 3. Механизм для продуктового кода **[замер]**

DACC переносит в компиляцию документы: реестр собирается как крейт. Для кода продукта на пилоте
проверен вход, которого в DACC пока нет.

- **Процедурный макрос** `check_crate!()` в корне каждого крейта. Файл вызова он узнаёт через
  `proc_macro::Span::local_file()` (стабильно с Rust 1.88), обходит `src/` и выдаёт
  `compile_error!` с путём файла и действием.
- **Отслеживание без `build.rs`.** Файлы дерева модулей rustc отслеживает сам: правка любого из
  них перезапускает макрос. Внешний файл — например, список исключений крейта — подключается в
  вывод макроса через `include_bytes!` и тоже начинает отслеживаться.
- **Один код вердикта — два входа.** Макрос даёт сигнал при сборке. Бинарь на том же коде
  проходит весь workspace без компиляции: выдаёт полный перечень (у макроса нарушения всплывают
  волнами — крейт с ошибкой останавливает проверку зависимых) и ловит крейт, из которого вызов
  макроса удалён. На всех мутациях текст вердикта у двух входов совпал дословно.
- **Production-строки внутри макроса.** Номера строк у разобранного текста даёт
  `proc_macro2::fallback::force()` с фичей `span-locations` — публичный, но скрытый из
  документации API.

| Замер | Результат |
|---|---|
| охват | 1376 файлов, 21 крейт |
| нарушений правила размера на рабочем дереве | 49; прежний скрипт с охватом, заданным строкой пути, видел 3 |
| совпадение с прежним счётчиком | везде, кроме одного файла, где ошибался прежний счётчик |
| макрос, проверка крейта | 16–70 мс при кэше разбора по содержимому (без кэша на крупном крейте — 268 мс) |
| бинарь, весь workspace | 0,1–0,8 с, без компиляции |
| правка списка исключений крейта | пересобирается этот крейт и его зависимые; центральный список пересобирал все 21 |

## 4. Чего компиляция не может

1. **Запустить код.** Можно потребовать типизированную ссылку на тест, но не его результат.
2. **Увидеть переход.** Поднять предел в списке исключений или дописать туда свой файл — сборка
   зелёная **[замер]**. «Выросло», «ослаблено», «кто автор» — свойства пары состояний и человека.
3. **Проверить собственное присутствие.** Удалённый вызов макроса или удалённый `#![deny]`
   ошибки не дают **[замер]**; полноту судит внешний шаг.
4. **Быть точной во времени.** Перезапуск в cargo привязан к mtime: удаление и подмена файла
   через `mv` ловятся (меняется mtime каталога), запись на месте с возвратом старого mtime
   (`cp -p`, `touch -d`) — нет **[замер]**. rustc в этом случае тоже не пересобирает крейт.
5. **Быть неподкупной.** Код правил лежит в дереве, которое правит автор.

## 5. Четыре исследования

**И1. Ось «форма / поведение / переход».** Добавить её к шкале силы гарантий («компилятор /
хук + CI / по требованию»): правило о форме обязано стремиться к компилятору, о поведении — к
исполнению с типизированной ссылкой на тест, о переходе — к точке интеграции. Правило о форме,
оставленное в CI, — долг с названной причиной. Попутно: классификация проверок по этой оси как
часть `survey` (§2) и метрика «налога скриптов» — доля мета-проверок, существующих ради
честности скриптов.

**И2. Вход `rule!` в продуктовые крейты.** Процедурный макрос (§3) вместо скана в `build.rs`
реестрового крейта: сигнал при сборке *каждого* крейта продукта без зависимости продукта от
реестра; калитка — бинарь на том же коде вердикта; полнота — `component!`. Что учесть:
- скан, перезапускаемый по `rerun-if-changed` на каталоги, наследует окно §4 п.4 — калитка не
  должна доверять фингерпринту cargo и сканирует безусловно;
- `cargo::warning` у продукта, где гейт нулевых предупреждений считает строки `warning`,
  краснит этот гейт, а под обёрткой тихой сборки текст предупреждения не виден — допустимы
  только ошибки;
- список исключений — на крейт, с проверкой в обе стороны и строгим храповиком: вырос выше
  предела, уменьшился без понижения предела, запись на маленький или несуществующий файл — всё
  ошибки.

**И3. Граница прав калитки.** Продолжение `w-ci-hardening`: калитка собирается из закреплённой
версии, а не из проверяемого дерева; ослабление базлайна или исключений (рост предела, новая
запись, удалённый вызов проверки) вычисляется сравнением «до/после» и принимается только с
подписью владельца; ужесточение свободно.

**И4. Внешнее погашение записи базлайна.** У продукта свой реестр долга. Если погашение записи
`rule!` — только ссылка на работу DACC, у продукта появятся два реестра долга. Нужна
типизированная внешняя ссылка — на запись долга продукта.

Попутное замечание: внешних крейтов DACC продукту не добавляет (все уже есть в его
`Cargo.lock`), но патч-версии `syn`, `chrono` и `proc-macro2` у DACC новее.

## Приложение. Прототип

Ниже — прототип продукта-пилота: счётчик production-строк, общий вердикт, макрос и бинарь.
Лицензия — как у DACC. Счётчик — лексер на `proc-macro2` без `syn`; на 1376 файлах
расходится с прежним счётчиком только там, где ошибался прежний.

**`Cargo.toml` крейта-макроса**

```toml
[package]
name = "locguard"
version = "0.0.0"
edition = "2021"
publish = false

[lib]
proc-macro = true

[dependencies]
proc-macro2 = { version = "1", features = ["span-locations"] }
```


**`build.rs` крейта-макроса — только ради `OUT_DIR` для кэша**

```rust
// Пустой: нужен только чтобы у locguard был OUT_DIR — там живёт кэш разбора.
fn main() {}
```


**`src/lib.rs` — макрос**

```rust
//! locguard — ошибка компиляции, если production-файл крейта длиннее лимита.
//!
//! Вызов: `::locguard::check_crate!();` в корне крейта (lib.rs или main.rs). Правила — `check.rs`.
//! Список исключений крейта отслеживается rustc через `include_bytes!` в выводе макроса.
//! Кэш разбора — в `OUT_DIR` самого locguard (внутри target), ключ — хэш содержимого.
//!
//! ТОЛЬКО ДЛЯ ЗАМЕРА: `LOCGUARD_TIMING=<файл>` дописывает время макроса. На вердикт не влияет.
use proc_macro::{Span, TokenStream};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

mod check;
mod counter;

const CACHE_DIR: &str = concat!(env!("OUT_DIR"), "/parse-cache");

fn workspace_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(d) = cur {
        if std::fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|s| s.lines().any(|l| l.trim() == "[workspace]")) {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

fn err(msg: &str) -> String {
    format!("compile_error!({msg:?});")
}

#[proc_macro]
pub fn check_crate(_input: TokenStream) -> TokenStream {
    let t0 = Instant::now();
    let Some(root_file) = Span::call_site().local_file() else {
        return err("locguard: не удалось определить файл вызова").parse().unwrap();
    };
    let root_file = std::fs::canonicalize(&root_file).unwrap_or(root_file);
    let src_dir = root_file.parent().unwrap_or(Path::new(".")).to_path_buf();
    let crate_dir = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .and_then(|p| std::fs::canonicalize(p).ok())
        .unwrap_or_else(|| src_dir.parent().unwrap_or(&src_dir).to_path_buf());
    let Some(ws) = workspace_root(&crate_dir) else {
        return err("locguard: корень workspace не найден").parse().unwrap();
    };

    proc_macro2::fallback::force(); // номера строк у разобранного текста
    let o = check::check_crate(&ws, &crate_dir, &src_dir, Some(Path::new(CACHE_DIR)), false);
    proc_macro2::fallback::unforce();

    let mut out = String::new();
    if let Some(a) = &o.allow_file {
        out.push_str(&format!("const _: &[u8] = include_bytes!({:?});", a.display().to_string()));
    }
    for e in &o.errors {
        out.push_str(&err(e));
    }
    if let Ok(tf) = std::env::var("LOCGUARD_TIMING") {
        let krate = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
        if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(tf) {
            let _ = writeln!(
                fh,
                "{krate}\tфайлов {}\tразобрано {}\tиз кэша {}\t{} мс",
                o.files,
                o.parsed,
                o.cache_hits,
                t0.elapsed().as_millis()
            );
        }
    }
    out.parse().unwrap()
}
```


**`src/check.rs` — общий вердикт**

```rust
//! Общий вердикт locguard: один код для макроса (сборка) и для `locguard-report` (гейт, отчёт).
//!
//! Лимиты: 1000 production-строк; 2000 для тестовых файлов (`test` в имени или `/tests/`).
//! Исключения — список крейта `<крейт>/locguard.allow`, строки `путь<TAB>cap`, путь от каталога
//! крейта. Правила списка — в обе стороны, храповик строгий:
//!   файл выше лимита и не в списке → ошибка;   в списке и вырос выше cap → ошибка;
//!   в списке и уже ≤ лимита → ошибка;          в списке и уменьшился ниже cap → ошибка;
//!   запись на несуществующий файл → ошибка;    формат строки нарушен → ошибка.
use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hasher;
use std::path::{Path, PathBuf};

pub const LIMIT: usize = 1000;
pub const TEST_LIMIT: usize = 2000;
pub const ALLOW_FILE: &str = "locguard.allow";
/// Меняется вместе со счётчиком: старые записи кэша просто перестают совпадать.
const COUNTER_VERSION: u32 = 1;

pub struct Outcome {
    pub errors: Vec<String>,
    /// (путь от корня workspace, production, физически, лимит) — только разобранные файлы.
    pub rows: Vec<(String, usize, usize, usize)>,
    pub allow_file: Option<PathBuf>,
    pub files: usize,
    pub parsed: usize,
    pub cache_hits: usize,
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn is_test_file(rel: &str) -> bool {
    let base = rel.rsplit('/').next().unwrap_or(rel);
    base.contains("test") || rel.contains("/tests/")
}

/// Кэш по содержимому: ключ — версия счётчика, длина и SipHash байтов. Устареть не может:
/// другое содержимое — другой ключ. Запись атомарна (tmp + rename) — параллельные rustc не мешают.
fn measure_cached(path: &Path, bytes: &[u8], cache: Option<&Path>, hits: &mut usize) -> Option<(usize, usize)> {
    let key = cache.map(|dir| {
        let mut h = std::hash::DefaultHasher::new();
        h.write(bytes);
        dir.join(format!("v{COUNTER_VERSION}-{}-{:016x}", bytes.len(), h.finish()))
    });
    if let Some(k) = &key {
        if let Some((a, b)) = std::fs::read_to_string(k).ok().and_then(|s| {
            let (a, b) = s.trim().split_once(' ')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        }) {
            *hits += 1;
            return Some((a, b));
        }
    }
    let r = crate::counter::measure(path)?;
    if let Some(k) = &key {
        let tmp = k.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::write(&tmp, format!("{} {}", r.0, r.1)).is_ok() {
            let _ = std::fs::rename(&tmp, k);
        }
    }
    Some(r)
}

pub fn check_crate(ws: &Path, crate_dir: &Path, src_dir: &Path, cache: Option<&Path>, all_rows: bool) -> Outcome {
    let rel_ws = |p: &Path| p.strip_prefix(ws).unwrap_or(p).display().to_string();
    let rel_crate = |p: &Path| p.strip_prefix(crate_dir).unwrap_or(p).display().to_string();
    let mut o = Outcome { errors: vec![], rows: vec![], allow_file: None, files: 0, parsed: 0, cache_hits: 0 };

    let allow_path = crate_dir.join(ALLOW_FILE);
    let allow_rel = rel_ws(&allow_path);
    let mut allow: BTreeMap<String, usize> = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(&allow_path) {
        o.allow_file = Some(allow_path.clone());
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once('\t').and_then(|(p, c)| c.trim().parse::<usize>().ok().map(|c| (p, c))) {
                Some((p, c)) => {
                    allow.insert(p.to_string(), c);
                }
                None => o.errors.push(format!("{allow_rel}:{}: строка не в формате путь<TAB>cap", i + 1)),
            }
        }
    }

    let mut files = Vec::new();
    rs_files(src_dir, &mut files);
    files.sort();
    o.files = files.len();
    if files.is_empty() {
        o.errors.push(format!("{}: просканировано 0 файлов", rel_ws(src_dir)));
        return o;
    }
    if let Some(c) = cache {
        let _ = std::fs::create_dir_all(c);
    }

    let mut seen = BTreeSet::new();
    for f in &files {
        let (rw, rc) = (rel_ws(f), rel_crate(f));
        seen.insert(rc.clone());
        let limit = if is_test_file(&rw) { TEST_LIMIT } else { LIMIT };
        let Ok(bytes) = std::fs::read(f) else {
            o.errors.push(format!("{rw}: не прочитан — проверка невозможна"));
            continue;
        };
        // production ≤ физических: разбор нужен только файлам длиннее лимита и файлам из списка.
        let physical = bytes.iter().filter(|&&c| c == b'\n').count();
        if physical <= limit && !allow.contains_key(&rc) && !all_rows {
            continue;
        }
        o.parsed += 1;
        let Some((prod, total)) = measure_cached(f, &bytes, cache, &mut o.cache_hits) else {
            o.errors.push(format!("{rw}: не разобран лексером — проверка невозможна"));
            continue;
        };
        // Как у текущего гейта: тестовый файл считается целиком против своего лимита.
        let prod = if limit == TEST_LIMIT { total } else { prod };
        o.rows.push((rw.clone(), prod, total, limit));
        match allow.get(&rc) {
            None if prod > limit => o.errors.push(format!(
                "{rw}: {prod} production-строк > лимита {limit}; разбейте файл (исключения — {allow_rel})"
            )),
            Some(&cap) if prod > cap => o.errors.push(format!(
                "{rw}: {prod} production-строк — вырос выше записи исключения ({cap}); разбейте файл"
            )),
            Some(_) if prod <= limit => o.errors.push(format!(
                "{rw}: {prod} production-строк ≤ {limit}, а запись исключения осталась — удалите её из {allow_rel}"
            )),
            Some(&cap) if prod < cap => o.errors.push(format!(
                "{rw}: файл уменьшился до {prod} — понизьте cap в {allow_rel} с {cap} до {prod} (храповик)"
            )),
            _ => {}
        }
    }
    for p in allow.keys() {
        if !seen.contains(p) {
            o.errors.push(format!("{allow_rel}: запись на несуществующий файл {p} — удалите её"));
        }
    }
    o
}
```


**`src/counter.rs` — счётчик**

```rust
//! Счётчик production-строк: токен-деревья proc-macro2 без syn.
//! `#[cfg(test)]`-items вычитаются; неопознанная конструкция — консервативно.
#![allow(dead_code)]
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::BTreeSet;
use std::path::Path;

fn is_test_cfg(attr_body: &TokenStream) -> bool {
    let toks: Vec<TokenTree> = attr_body.clone().into_iter().collect();
    match toks.as_slice() {
        [TokenTree::Ident(i), TokenTree::Group(g)] if i == "cfg" => requires_test(&g.stream()),
        _ => false,
    }
}

fn requires_test(s: &TokenStream) -> bool {
    let toks: Vec<TokenTree> = s.clone().into_iter().collect();
    match toks.as_slice() {
        [TokenTree::Ident(i)] => i == "test",
        [TokenTree::Ident(i), TokenTree::Group(g)] if i == "all" => {
            let mut cur: Vec<TokenTree> = Vec::new();
            let mut parts: Vec<TokenStream> = Vec::new();
            for t in g.stream() {
                if matches!(&t, TokenTree::Punct(p) if p.as_char() == ',') {
                    parts.push(cur.drain(..).collect());
                } else {
                    cur.push(t);
                }
            }
            if !cur.is_empty() {
                parts.push(cur.into_iter().collect());
            }
            parts.iter().any(requires_test)
        }
        _ => false,
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Semi,        // use / static / type / const X: T = ...;
    BraceOrSemi, // mod / fn / impl / trait / struct / enum / union / macro! / if / match ...
    Unknown,     // поле, ветка match, выражение — вычитается консервативно
}

fn item_kind(toks: &[TokenTree], mut k: usize) -> Kind {
    loop {
        // пропуск модификаторов: pub, pub(..), unsafe, async, default, extern "C"
        match toks.get(k) {
            Some(TokenTree::Ident(i)) if i == "pub" => {
                k += 1;
                if matches!(toks.get(k), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis) {
                    k += 1;
                }
            }
            Some(TokenTree::Ident(i)) if i == "unsafe" || i == "async" || i == "default" => k += 1,
            Some(TokenTree::Ident(i)) if i == "extern" => {
                k += 1;
                if matches!(toks.get(k), Some(TokenTree::Literal(_))) {
                    k += 1;
                }
            }
            _ => break,
        }
    }
    match toks.get(k) {
        Some(TokenTree::Ident(i)) => match i.to_string().as_str() {
            "mod" | "fn" | "impl" | "trait" | "struct" | "enum" | "union" => Kind::BraceOrSemi,
            "use" | "static" | "type" | "let" => Kind::Semi,
            "if" | "match" | "while" | "for" | "loop" => Kind::BraceOrSemi,
            _ if matches!(toks.get(k + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') => {
                Kind::BraceOrSemi // macro invocation: `thread_local! { .. }`
            }
            "const" => match toks.get(k + 1) {
                Some(TokenTree::Ident(n)) if n == "fn" || n == "unsafe" || n == "async" || n == "extern" => {
                    Kind::BraceOrSemi
                }
                _ => Kind::Semi,
            },
            _ => Kind::Unknown,
        },
        _ => Kind::Unknown,
    }
}

fn walk(ts: TokenStream, out: &mut BTreeSet<usize>) {
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    let mut i = 0;
    while i < toks.len() {
        // `#` `[...]` — outer-атрибут. Inner `#![cfg(test)]` (`#` `!` `[..]`) — файл целиком.
        if let TokenTree::Punct(p) = &toks[i] {
            if p.as_char() == '#' {
                let mut j = i + 1;
                let inner = matches!(toks.get(j), Some(TokenTree::Punct(q)) if q.as_char() == '!');
                if inner {
                    j += 1;
                }
                if let Some(TokenTree::Group(g)) = toks.get(j) {
                    if g.delimiter() == Delimiter::Bracket && is_test_cfg(&g.stream()) {
                        let start = p.span().start().line;
                        if inner {
                            out.insert(usize::MAX); // маркер «весь файл тестовый»
                            return;
                        }
                        let mut k = j + 1;
                        while matches!(toks.get(k), Some(TokenTree::Punct(q)) if q.as_char() == '#') {
                            k += 2; // следующие атрибуты
                        }
                        let kind = item_kind(&toks, k);
                        let mut end = start;
                        let mut m = k;
                        match kind {
                            Kind::Unknown => {
                                if let Some(t) = toks.get(k) {
                                    end = t.span().end().line;
                                }
                            }
                            Kind::Semi | Kind::BraceOrSemi => {
                                while m < toks.len() {
                                    match &toks[m] {
                                        TokenTree::Punct(q) if q.as_char() == ';' => {
                                            end = q.span().end().line;
                                            break;
                                        }
                                        TokenTree::Group(b)
                                            if b.delimiter() == Delimiter::Brace
                                                && kind == Kind::BraceOrSemi =>
                                        {
                                            end = b.span().end().line;
                                            break;
                                        }
                                        t => end = t.span().end().line,
                                    }
                                    m += 1;
                                }
                            }
                        }
                        for l in start..=end {
                            out.insert(l);
                        }
                        i = m + 1;
                        continue;
                    }
                }
            }
        }
        if let TokenTree::Group(g) = &toks[i] {
            walk(g.stream(), out); // вложенные блоки (impl, fn, mod)
        }
        i += 1;
    }
}

pub(crate) fn measure(path: &Path) -> Option<(usize, usize)> {
    let src = std::fs::read_to_string(path).ok()?;
    let total = src.lines().count();
    let ts: TokenStream = src.parse().ok()?;
    let mut test = BTreeSet::new();
    walk(ts, &mut test);
    if test.contains(&usize::MAX) {
        return Some((0, total));
    }
    Some((total - test.len().min(total), total))
}
```


**бинарь-отчёт `src/main.rs` (включает `check.rs` и `counter.rs` через `#[path]`)**

```rust
//! locguard-report — тот же вердикт, что у макроса, но по всему workspace за один проход и без
//! компиляции: полный перечень нарушений (без «волн») и проверка присутствия макроса в каждом
//! члене. Это форма для гейта.
//!
//! usage: locguard-report <корень workspace> [--require-macro] [--rows <файл.tsv>] [--all-rows]
//! exit: 0 — чисто, 1 — нарушения, 2 — ошибка запуска.
use std::path::{Path, PathBuf};
use std::time::Instant;

#[path = "../../locguard/src/check.rs"]
mod check;
#[path = "../../locguard/src/counter.rs"]
mod counter;

fn members(ws: &Path) -> Vec<PathBuf> {
    let toml = std::fs::read_to_string(ws.join("Cargo.toml")).unwrap_or_default();
    let Some(after) = toml.split_once("members") else { return vec![] };
    let list = after.1.split_once(']').map(|x| x.0).unwrap_or("");
    list.lines()
        .filter_map(|l| l.trim().strip_prefix('"').and_then(|s| s.split_once('"')).map(|x| ws.join(x.0)))
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(ws) = args.first().map(PathBuf::from).and_then(|p| std::fs::canonicalize(p).ok()) else {
        eprintln!("usage: locguard-report <корень workspace> [--require-macro] [--rows <файл>] [--all-rows]");
        std::process::exit(2);
    };
    let require_macro = args.iter().any(|a| a == "--require-macro");
    let all_rows = args.iter().any(|a| a == "--all-rows");
    let rows_out = args.iter().position(|a| a == "--rows").and_then(|i| args.get(i + 1));

    let t0 = Instant::now();
    let ms = members(&ws);
    if ms.is_empty() {
        eprintln!("locguard-report: в {}/Cargo.toml нет members", ws.display());
        std::process::exit(2);
    }
    let (mut errors, mut rows, mut files, mut parsed) = (vec![], vec![], 0, 0);
    for m in &ms {
        let src = m.join("src");
        let root = ["lib.rs", "main.rs"].iter().map(|f| src.join(f)).find(|p| p.exists());
        let rel = m.strip_prefix(&ws).unwrap_or(m).display().to_string();
        let Some(root) = root else {
            errors.push(format!("{rel}: нет src/lib.rs и src/main.rs"));
            continue;
        };
        if require_macro && !std::fs::read_to_string(&root).unwrap_or_default().contains("locguard::check_crate!") {
            errors.push(format!("{rel}: в корне крейта нет ::locguard::check_crate!() — крейт вне проверки"));
        }
        let o = check::check_crate(&ws, m, &src, None, all_rows);
        files += o.files;
        parsed += o.parsed;
        errors.extend(o.errors);
        rows.extend(o.rows);
    }
    if let Some(path) = rows_out {
        let text: String = rows.iter().map(|(p, a, b, l)| format!("{p}\t{a}\t{b}\t{l}\n")).collect();
        let _ = std::fs::write(path, text);
    }
    for e in &errors {
        println!("{e}");
    }
    println!(
        "locguard-report: крейтов {}, файлов {files}, разобрано {parsed}, нарушений {}, {} мс",
        ms.len(),
        errors.len(),
        t0.elapsed().as_millis()
    );
    std::process::exit(if errors.is_empty() { 0 } else { 1 });
}
```

