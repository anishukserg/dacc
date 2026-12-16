//! Разбор журнала диагностики для `cargo dacc digest` (решение 71): ридер
//! читает существующие журналы и ничего не запускает. Журнал cargo с
//! `--message-format=json` — смешанный поток: строки-объекты cargo
//! (compiler-message, compiler-artifact, build-finished) вперемешку с сырым
//! выводом libtest («test … ok», блоки «---- имя stdout ----», «test
//! result:»). Журнал без JSON — лог шага калитки или CI-лог — несёт те же
//! заголовки error[/warning: и блоки libtest строками. Оба режима дают один
//! [`Digest`] одним проходом.
//!
//! Короткая форма `--message-format=short` (заголовок и спан в одной строке) и
//! вывод `cargo nextest run` читаются тем же проходом: первая — как заголовок со
//! спаном (`digest_text::short_head`), второй — `digest_nextest`, куда уходят
//! все строки прогона от его заголовка до итога.
//!
//! Границы названы, а не скрыты: строка, начинающаяся с «{», считается
//! сообщением cargo, только если разбирается как объект JSON с полем
//! `reason` — тест, печатающий JSON в свой stdout, от сообщения cargo
//! неотличим; сырой текст судится по строкам.
//!
//! Граница читателя: строка, начинающаяся с `{"reason":` (так cargo пишет каждое
//! своё сообщение), но не разобранная `json_read` — глубже 1024 уровней (цепочка
//! из сотен разных макросов), оборвана или не JSON, — не подавляется, а
//! становится ошибкой «unreadable cargo JSON line» с местом `<файл>:N:1` (имя
//! файла, как его называет digest; без имени — `<log>`) и выводом FAILED, exit 1:
//! журнал, потерявший сообщение cargo, чистым назвать нельзя. Строка с `{` без
//! такого начала — текст теста, и судится как текст. Внутри открытого прогона
//! libtest строка с таким началом тоже вывод теста (`--nocapture`), и судится
//! как текст: ошибкой она становится только вне прогона.
//!
//! Прогон libtest открыт заголовком «running N tests» и закрыт сводкой «test
//! result:». Всё внутри него, кроме структуры libtest, — вывод теста: заголовки
//! «error…»/«warning…» (`--nocapture`, ожидаемые «error[…]» `compile_fail`
//! doctest), а также всё, что тест запустил с унаследованным stdio, — дочерний
//! cargo с его «could not compile» и собственным вложенным прогоном: вложенные
//! заголовок и сводка отслеживаются глубиной, а их счёт родителю не
//! прибавляется. Независимый процесс, пишущий в тот же журнал, пока идёт прогон,
//! от дочернего неотличим, и его провал не судится. Прогон, который не закрыт к
//! концу журнала (бинарник упал, убит, журнал обрезан), — ошибка сам по себе.
//! Если cargo сказал об этом словами «test failed, to rerun» с хвостом «Caused
//! by: process didn't exit successfully», прогон считается оборванным на месте и
//! следующие читаются как свои; без хвоста то же слово — вывод дочернего cargo.
//! Тот же итог вне прогона (цель с `harness = false`, падение при выходе) —
//! корневая ошибка сам по себе, во вложенном прогоне он закрывает только
//! вложенный: дочерний процесс умер, родитель жив.
//! Мёртвый бинарник, чьи stdout и stderr сохранены раздельно, виден двумя
//! следами — прогон без сводки и слово cargo о том, как он умер; их парит
//! `Digest::settle` на весь digest, и бинарник считается один раз.
//! После обрыва без слова cargo следующие прогоны выглядят вложенными, их
//! подробности теряются, вердикт — нет.
//! Сводка, насчитавшая «N failed», называет провал и без строк «FAILED»; имена
//! берутся из списка «failures:» того же прогона, не больше, чем насчитала
//! сводка, — отчёт, напечатанный тестом с такой же строкой, провалов не
//! плодит. Тест, печатающий «failures:» в блок упавшего, закрывает этим свой
//! блок. Перерисовка полосы прогресса (`\r`), escape-последовательности ANSI
//! (`CARGO_TERM_COLOR=always`, в том числе внутри JSON-строки rendered) и
//! префикс времени CI срезаются до разбора.
//!
//! Производные ошибки (`could not compile`, `aborting due to`, `test failed,
//! to rerun`, `N targets failed:`) не множат корневые причины: при корне —
//! ошибке или упавшем тесте — они свёрнуты счётчиком; без корня (хвост журнала,
//! тестовый бинарник, упавший по сигналу, без блока `---- stdout ----`) сами
//! служат свидетельством провала и идут в ошибки.

use super::digest_json::{is_cargo_shaped, parse_line};
use super::digest_list;
pub(crate) use super::digest_msg::Msg;
use super::digest_msg::Spot;
use super::digest_nextest::Nextest;
use super::digest_run::{Block, Tests};
use super::digest_text::{
    cargo_status, clean_line, crash_detail, crash_follows, derivative, head_of, run_closer,
    run_header, short_head, span_of, squeeze, strip_time, test_line,
};
use crate::json_read::Value;

/// Итог разбора журналов: различное — по одному, повторы — счётчиком.
#[derive(Default, Debug)]
pub(crate) struct Digest {
    /// Различные сообщения ошибки: код, заголовок, первый спан, повторы.
    pub(crate) errors: Vec<Msg>,
    /// Предупреждения тем же строем.
    pub(crate) warnings: Vec<Msg>,
    /// Упавшие тесты: имя, место паники и суть.
    pub(crate) failed: Vec<Fail>,
    /// Прошедшие тесты — счётчиком.
    pub(crate) passed: usize,
    /// Игнорированные тесты — счётчиком; у nextest это пропущенные: игнорированные
    /// и отфильтрованные он не различает.
    pub(crate) ignored: usize,
    /// Часть `ignored`, которую назвал nextest: пропущенные — не шедшие тесты.
    pub(crate) skipped: usize,
    /// Итог nextest виден: пропущенные в тексте называются `skipped`, а не `ignored`.
    pub(crate) nextest: bool,
    /// Сколько прогонов nextest закрыто строкой `Summary [ … ] N tests run`:
    /// свидетельство, что прогон был, даже пустой (`0 tests run`). Подмена
    /// подкоманды псевдонимом печатает совсем другое и итога не даёт.
    pub(crate) summaries: usize,
    /// Строки, свёрнутые прочей: заметки, артефакты, хвосты блоков, имена.
    pub(crate) suppressed: usize,
    /// Всего строк журнала.
    pub(crate) lines: usize,
    /// Хоть одна структура распознана: без неё непустой журнал — отказ, а не
    /// чистота (охрана «не понял ничего»).
    pub(crate) understood: bool,
    /// Имена файлов мест, общие у повторов: место сообщения не копит строку.
    names: std::collections::HashMap<String, std::rc::Rc<str>>,
    /// Производные ошибки (итог cargo, каскад) до решения, есть ли корень:
    /// [`Digest::settle`] сворачивает их при корне и поднимает в ошибки без него.
    cascade: Vec<Msg>,
    /// Прогоны libtest, не закрытые сводкой к концу журнала: слова cargo о них
    /// в этом файле нет, и «как умер» мог остаться в другом файле.
    unfinished: usize,
    /// Прогоны, оборванные на глазах словом cargo («Caused by»): их «как умер»
    /// — сама эта строка, и парить их с чужими следами нечем.
    cut: usize,
    /// «process didn't exit successfully» вне прогона: как умер бинарник.
    /// [`Digest::settle`] парит их с оборванными прогонами всех файлов, чтобы
    /// один мёртвый бинарник, чьи stdout и stderr сохранены раздельно, не
    /// считался дважды.
    crashes: Vec<Msg>,
}

/// Упавший тест: имя, место паники и первые строки её сообщения.
#[derive(Debug)]
pub(crate) struct Fail {
    pub(crate) name: String,
    /// `файл:строка:столбец` паники; пусто, когда блока stdout не было.
    pub(crate) place: String,
    /// Первые строки сообщения паники, свёрнутые в одну.
    pub(crate) detail: String,
}

/// Разбор журнала без имени файла: место отвергнутой строки — `<log>:N`.
pub(crate) fn parse(text: &str) -> Digest {
    parse_named(text, "<log>")
}

/// Разбор одного журнала: один проход по строкам, JSON и текст в одном цикле.
/// `name` — как digest называет журнал в местах, которые строит сам (строка,
/// отвергнутая читателем).
pub(crate) fn parse_named(text: &str, name: &str) -> Digest {
    let mut digest = Digest::default();
    let mut tests = Tests::default();
    // Заголовок ошибки/предупреждения без спана: спан идёт следующей строкой.
    let mut pending: Option<(bool, Option<String>, String)> = None;
    let mut block: Option<Block> = None;
    // Вывод `cargo nextest run`: его строки и вывод тестов в них читает он сам.
    let mut nextest = Nextest::default();
    // Хоть один блок stdout упавшего уже закрыт: только после блоков второе
    // «failures:» открывает сводный список имён, который избыточен — блоки
    // уже назвали каждого — и сворачивается. Флаг живёт в пределах одного
    // прогона libtest: сводка его сбрасывает, иначе блоки следующего бинарника
    // принимались бы за список имён.
    let mut blocks_seen = false;
    // Глубина открытых прогонов libtest: заголовок «running N tests» её
    // увеличивает, сводка «test result:» уменьшает. Прогон глубже первого —
    // вывод дочернего cargo, который тест запустил с унаследованным stdio: он
    // чужой, его строки и счёт родителю не принадлежат. Глубина в конце журнала
    // — число оборванных прогонов: бинарник упал, убит или журнал обрезан.
    let mut depth = 0usize;
    // Прогоны, оборванные на глазах: после «Caused by: process didn't exit
    // successfully» глубина обнуляется, и следующие прогоны читаются как свои.
    let mut cut = 0usize;
    // Пока прогон открыт, заголовки «error…»/«warning…» — вывод теста.
    let mut hide = false;
    let mut naming = false;
    let mut listing = false;
    let lines: Vec<&str> = text.lines().collect();
    digest.lines = lines.len();
    let mut at = 0;
    while at < lines.len() {
        // Перерисовка полосы прогресса, цвет ANSI и префикс времени CI (форма
        // GitHub Actions) срезаются до разбора: выгруженный журнал несёт их на
        // каждой строке.
        let plain = clean_line(lines[at]);
        let line = strip_time(&plain);
        at += 1;
        // Блок stdout упавшего теста читается до своей границы.
        if let Some(mut open) = block.take() {
            if open.boundary(line) {
                digest.suppressed += open.rest;
                if let Some(fail) = open.finish() {
                    tests.enrich(fail);
                }
                blocks_seen = true;
                // Строка границы судится основным циклом, а не съедается.
                at -= 1;
            } else {
                open.feed(line);
                block = Some(open);
            }
            continue;
        }
        // Прогон nextest не внутри прогона libtest: от своего заголовка до итога.
        if depth == 0 && nextest.take(line, &mut digest) {
            continue;
        }
        // Вложенный прогон: всё, кроме его заголовка и сводки, — чужой вывод.
        if depth > 1 && !run_header(line.trim()) && !line.trim().starts_with("test result:") {
            // Вложенный прогон умер по сигналу: сводки он не напечатает, и
            // глубина не должна застрять на его счёт — родитель жив.
            if head_of(line.trim()).is_some_and(|(_, _, head)| run_closer(&head))
                && crash_follows(&lines[at..])
            {
                depth -= 1;
            }
            digest.suppressed += usize::from(!line.trim().is_empty());
            continue;
        }
        // Сообщение cargo: строка-объект JSON с полем reason.
        if line.starts_with('{') {
            match parse_line(line) {
                Some(value) if value.get("reason").and_then(Value::as_str).is_some() => {
                    digest.cargo_line(&value);
                    continue;
                }
                // Строка в форме сообщения cargo, которую читатель отверг, не
                // выпадает молча — вне прогона libtest; внутри него строка с
                // таким началом — вывод теста (`--nocapture`), то есть текст.
                None if !hide && is_cargo_shaped(line) => {
                    digest.unreadable_line(name, at);
                    continue;
                }
                _ => {}
            }
        }
        let trimmed = line.trim();
        // Заголовок ошибки или предупреждения; прежний заголовок без спана
        // сворачивается прежде, чем новый займёт его место. Короткая форма
        // (`--message-format=short`) несёт спан в той же строке.
        let found = head_of(trimmed)
            .map(|(is_error, code, head)| (is_error, code, head, None))
            .or_else(|| short_head(trimmed).map(|(e, c, h, span)| (e, c, h, Some(span))));
        if let Some((is_error, code, head, inline)) = found {
            digest.understood = true;
            // Внутри прогона заголовок — вывод теста: `--nocapture`, `compile_fail`
            // doctest печатают ожидаемые «error[…]». «test failed, to rerun» с
            // хвостом «Caused by: process didn't exit successfully» — слово
            // cargo о бинарнике, который не вышел как libtest: прогон оборван,
            // дальше идут следующие. Тот же итог без хвоста — вывод дочернего
            // cargo, чей тест просто упал. Строка сама второй ошибкой не
            // считается: провал несёт оборванный прогон.
            if hide {
                if run_closer(&head) && crash_follows(&lines[at..]) {
                    cut += 1;
                    depth = 0;
                    hide = false;
                }
                digest.suppressed += 1;
                continue;
            }
            if let Some((was_error, was_code, was_head)) = pending.take() {
                digest.fold(was_error, was_code, String::new(), 0, 0, &was_head);
            }
            // Бинарник вне прогона libtest (цель с `harness = false`, падение
            // при выходе) умер: «Caused by: process didn't exit successfully» —
            // его собственный корень, а не каскад чужого. Обычный провал тестов
            // (код 101) такого хвоста не имеет.
            if code.is_none() && run_closer(&head) {
                if let Some(exit) = crash_detail(&lines[at..]) {
                    let msg = Msg::bare(None, squeeze(&exit), 1);
                    Digest::merge(&mut digest.crashes, msg);
                    digest.suppressed += 1;
                    continue;
                }
            }
            // Отказ nextest составить список тестов: бинарь называет строка под
            // заголовком, и без неё заголовок один на все бинарники.
            let head = digest_list::with_cause(&head, &lines[at..]).unwrap_or(head);
            if let Some((file, line_at, column)) = inline {
                digest.fold(is_error, code, file, line_at, column, &head);
            } else {
                pending = Some((is_error, code, head));
            }
            continue;
        }
        if let Some((is_error, code, head)) = pending.take() {
            if let Some((file, line_at, column)) = span_of(trimmed) {
                digest.fold(is_error, code, file, line_at, column, &head);
            } else {
                digest.fold(is_error, code, String::new(), 0, 0, &head);
                // Текущая строка — не спан; она судится на следующей итерации.
                at -= 1;
            }
            continue;
        }
        if span_of(trimmed).is_some() {
            // Спан без заголовка перед ним: производная строка.
            digest.understood = true;
            digest.suppressed += 1;
            continue;
        }
        if line.trim_end() == "failures:" {
            digest.understood = true;
            naming = blocks_seen;
            listing = true;
            continue;
        }
        // Список имён после «failures:» — перечень упавших, который назвал их
        // сам libtest; он единственный источник имён, когда блоков нет.
        if listing {
            // Имя в списке libtest — строка с отступом в четыре пробела.
            if line.starts_with("    ") && !trimmed.is_empty() {
                tests.list(trimmed);
                digest.suppressed += 1;
                continue;
            }
            listing = false;
        }
        if naming {
            if trimmed.starts_with("test result:") {
                // Сводка закрывает список имён и судится ниже, а не съедается.
                naming = false;
            } else {
                if !trimmed.is_empty() {
                    digest.suppressed += 1;
                }
                continue;
            }
        }
        if let Some(name) = trimmed
            .strip_prefix("---- ")
            .and_then(|rest| rest.strip_suffix(" stdout ----"))
        {
            digest.understood = true;
            block = Some(Block::new(name));
            continue;
        }
        if trimmed.starts_with("test result:") {
            digest.understood = true;
            if depth > 1 {
                // Сводка вложенного прогона: счёт родителю не прибавляется.
                depth -= 1;
                digest.suppressed += 1;
                continue;
            }
            depth = 0;
            hide = false;
            blocks_seen = false;
            tests.result(trimmed);
            continue;
        }
        if run_header(trimmed) {
            digest.understood = true;
            if depth == 0 {
                tests.begin();
                hide = true;
            } else {
                digest.suppressed += 1;
            }
            depth += 1;
            continue;
        }
        if let Some((name, state)) = test_line(trimmed) {
            digest.understood = true;
            match state {
                "ok" => tests.passed_by_line += 1,
                "FAILED" => tests.failed.push(Fail {
                    name,
                    place: String::new(),
                    detail: String::new(),
                }),
                _ => tests.ignored_by_line += 1,
            }
            continue;
        }
        if !trimmed.is_empty() {
            // Статус cargo — понятая структура: чистая сборка не несёт ни
            // ошибок, ни тестов, и без этого читалась бы как нераспознанная.
            digest.understood |= cargo_status(trimmed);
            digest.suppressed += 1;
        }
    }
    if let Some(open) = block {
        digest.suppressed += open.rest;
        if let Some(fail) = open.finish() {
            tests.enrich(fail);
        }
    }
    if let Some((is_error, code, head)) = pending {
        digest.fold(is_error, code, String::new(), 0, 0, &head);
    }
    tests.into_digest(&mut digest);
    nextest.into_digest(&mut digest);
    digest.unfinished = depth;
    digest.cut = cut;
    digest
}

impl Digest {
    /// Вбирает другой журнал: различное сворачивается, счётчики суммируются.
    /// Для режима каталога — несколько журналов одного прогона.
    pub(crate) fn absorb(&mut self, other: Digest) {
        // Производные едут в общий список: судьбу решает `settle` один раз на
        // весь digest, а не на каждый файл — иначе корень в одном файле
        // (stdout) не гасил бы каскад в другом (stderr).
        for msg in other.cascade {
            Self::merge(&mut self.cascade, msg);
        }
        for msg in other.crashes {
            Self::merge(&mut self.crashes, msg);
        }
        self.unfinished += other.unfinished;
        self.cut += other.cut;
        for msg in other.errors {
            Self::merge(&mut self.errors, msg);
        }
        for msg in other.warnings {
            Self::merge(&mut self.warnings, msg);
        }
        self.failed.extend(other.failed);
        self.passed += other.passed;
        self.ignored += other.ignored;
        self.skipped += other.skipped;
        self.nextest |= other.nextest;
        self.summaries += other.summaries;
        self.suppressed += other.suppressed;
        self.lines += other.lines;
        self.understood |= other.understood;
    }

    /// Свёртка повтора: то же сообщение (код, заголовок) — счётчиком.
    pub(super) fn fold(
        &mut self,
        is_error: bool,
        code: Option<String>,
        file: String,
        line: usize,
        column: usize,
        head: &str,
    ) {
        let spot = (!file.is_empty()).then(|| Spot {
            file: std::rc::Rc::clone(
                self.names
                    .entry(file)
                    .or_insert_with_key(|f| f.as_str().into()),
            ),
            line,
            column,
        });
        let msg = Msg::at(code, spot, head.to_owned());
        // Производный заголовок (каскад компилятора, итог cargo) не множит
        // корневые причины (решение 71); ошибка-производная ждёт `settle`,
        // предупреждение-производная сразу сворачивается.
        if derivative(is_error, &msg.code, &msg.file, head) {
            if is_error {
                Self::merge(&mut self.cascade, msg);
            } else {
                self.suppressed += 1;
            }
            return;
        }
        let sink = if is_error {
            &mut self.errors
        } else {
            &mut self.warnings
        };
        Self::merge(sink, msg);
    }

    /// Решает судьбу производных ошибок разобранного журнала. Корень в журнале
    /// (ошибка или упавший тест) — производные сворачиваются счётчиком. Корня
    /// нет — хвост обрезанного журнала, тестовый бинарник, упавший по сигналу, —
    /// производная сама свидетельство провала и идёт в ошибки: иначе журнал,
    /// который назвал провал, читался бы как чистый.
    pub(crate) fn settle(&mut self) {
        // Мёртвый бинарник виден двумя следами: прогон без сводки (stdout) и
        // слово cargo о том, как он умер (stderr, а при `2>&1` — рядом). Каждый
        // след второго рода объясняет один оборванный прогон, поэтому в ошибки
        // идут все «как умер» (они подробнее), а общая строка «прогон оборван» —
        // только за теми прогонами, чьего «как умер» в журналах нет. Цель без
        // libtest оставляет «как умер» без пары — и остаётся корнем.
        let died: usize = self.crashes.iter().map(|msg| msg.count).sum();
        for msg in std::mem::take(&mut self.crashes) {
            Self::merge(&mut self.errors, msg);
        }
        let unexplained = self.unfinished.saturating_sub(died) + self.cut;
        self.unfinished = 0;
        self.cut = 0;
        if unexplained > 0 {
            let head = "a libtest run ended without a `test result:` summary (the test binary died, was killed or the log is cut)";
            let msg = Msg::bare(None, head.to_owned(), unexplained);
            Self::merge(&mut self.errors, msg);
        }
        let cascade = std::mem::take(&mut self.cascade);
        if self.errors.is_empty() && self.failed.is_empty() {
            self.errors = cascade;
        } else {
            self.suppressed += cascade.iter().map(|msg| msg.count).sum::<usize>();
        }
    }

    /// Складывает сообщение в список (см. [`Msg::merge_into`]).
    pub(super) fn merge(sink: &mut Vec<Msg>, msg: Msg) {
        Msg::merge_into(sink, msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failing_test_log_folds_into_one_digest() {
        let text = "{\"reason\":\"build-finished\",\"success\":true}\n\
                    \nrunning 2 tests\ntest tests::passes ... ok\ntest tests::boom ... FAILED\n\
                    \nfailures:\n\n---- tests::boom stdout ----\n\
                    thread 'tests::boom' (1) panicked at src/lib.rs:9:5:\nassertion failed\n\
                    note: run with `RUST_BACKTRACE=1`\n\nfailures:\n    tests::boom\n\n\
                    test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";
        let digest = parse(text);
        assert_eq!(digest.errors.len(), 0);
        assert_eq!(digest.passed, 1);
        assert_eq!(digest.failed.len(), 1);
        assert_eq!(digest.failed[0].name, "tests::boom");
        assert_eq!(digest.failed[0].place, "src/lib.rs:9:5");
        assert_eq!(digest.failed[0].detail, "assertion failed");
        assert!(digest.suppressed >= 2, "{:?}", digest.suppressed);
    }

    #[test]
    fn a_repeat_folds_whatever_its_place_and_keeps_the_first_named_place() {
        let at = |file: &str, line: usize| {
            let spans = if file.is_empty() {
                String::from("[]")
            } else {
                format!(
                    r#"[{{"file_name":"{file}","line_start":{line},"column_start":3,"is_primary":true}}]"#
                )
            };
            format!(
                r#"{{"reason":"compiler-message","message":{{"level":"error","code":{{"code":"E0425"}},"rendered":"error[E0425]: cannot find value `x`\n","spans":{spans}}}}}"#
            )
        };
        // Тот же код и текст в трёх местах — одно сообщение; безымянное первым
        // место не называет, и первым названным становится следующее.
        let digest = parse(&format!(
            "{}\n{}\n{}\n",
            at("", 0),
            at("src/a.rs", 7),
            at("src/b.rs", 9)
        ));
        assert_eq!(digest.errors.len(), 1);
        let error = &digest.errors[0];
        assert_eq!(error.count, 3);
        assert_eq!(
            (error.file.as_str(), error.line, error.column),
            ("src/a.rs", 7, 3)
        );
        // Другой текст или другой код — другое сообщение.
        let other = format!("{}\n{}\n", at("src/a.rs", 1), at("src/a.rs", 1))
            .replace("`x`", "`y`")
            .replacen("`y`", "`x`", 1);
        assert_eq!(parse(&other).errors.len(), 2);
    }

    #[test]
    fn a_compiler_message_folds_with_its_primary_span() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"rendered":"error[E0308]: mismatched types\n --> src/lib.rs:5:18\n","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
        let digest = parse(&format!("{line}\n{line}\n"));
        assert_eq!(digest.errors.len(), 1);
        let error = &digest.errors[0];
        assert_eq!(error.code.as_deref(), Some("E0308"));
        assert_eq!(error.file, "src/lib.rs");
        assert_eq!((error.line, error.column), (5, 18));
        assert_eq!(error.head, "mismatched types");
        assert_eq!(error.count, 2);
    }

    #[test]
    fn a_text_log_head_takes_the_span_that_follows_it() {
        let text =
            "error[E0308]: mismatched types\n --> src/lib.rs:5:18\nwarning: unused variable: x\n";
        let digest = parse(text);
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].file, "src/lib.rs");
        assert_eq!(digest.warnings.len(), 1);
        assert_eq!(digest.warnings[0].head, "unused variable: x");
    }

    #[test]
    fn a_test_printing_json_is_not_a_cargo_message() {
        let text = "{\"my\": \"output\"}\ntest t ... ok\n";
        let digest = parse(text);
        assert_eq!(digest.passed, 1);
        assert_eq!(digest.errors.len(), 0);
    }

    #[test]
    fn the_summary_after_the_name_list_is_not_swallowed() {
        // Сводка называет 7 прошедших, а построчно виден один: счёт берётся
        // из сводки — значит, строка «test result:» дошла до счётчика.
        let text = "test t1 ... ok\n\
                    \nfailures:\n\n---- t2 stdout ----\n\
                    thread 't2' (1) panicked at f.rs:1:1:\nboom\n\n\
                    failures:\n    t2\n\n\
                    test result: FAILED. 7 passed; 1 failed; 2 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.passed, 7);
        assert_eq!(digest.ignored, 2);
        assert_eq!(digest.failed.len(), 1);
    }

    #[test]
    fn a_cascade_head_folds_into_the_suppressed_count() {
        let text = "error[E0308]: mismatched types\n --> src/lib.rs:5:18\n\
                    error: could not compile `dacc` (bin) due to 1 previous error\n";
        let mut digest = parse(text);
        digest.settle();
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].code.as_deref(), Some("E0308"));
        assert_eq!(digest.errors[0].count, 1);
        assert!(digest.suppressed >= 1, "{:?}", digest.suppressed);
    }

    #[test]
    fn a_doctest_block_keeps_the_panic_place_after_the_harness_preamble() {
        let text = "running 1 test\ntest src/lib.rs - add (line 3) ... FAILED\n\
                    \nfailures:\n\n---- src/lib.rs - add (line 3) stdout ----\n\
                    Test executable failed (exit status: 101).\n\
                    \nthread 'main' panicked at src/lib.rs:5:1:\n\
                    assertion `left == right` failed\n\
                    \nnote: run with `RUST_BACKTRACE=1`\n\nfailures:\n    src/lib.rs - add (line 3)\n\n\
                    test result: FAILED. 0 passed; 1 failed; 0 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.failed.len(), 1);
        assert_eq!(digest.failed[0].name, "src/lib.rs - add (line 3)");
        assert_eq!(digest.failed[0].place, "src/lib.rs:5:1");
        assert_eq!(digest.failed[0].detail, "assertion `left == right` failed");
    }

    #[test]
    fn a_message_without_rendered_reads_its_message_field() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"message":"mismatched types","spans":[{"file_name":"src/lib.rs","line_start":5,"column_start":18,"is_primary":true}]}}"#;
        let digest = parse(&format!("{line}\n"));
        assert_eq!(digest.errors.len(), 1);
        assert_eq!(digest.errors[0].head, "mismatched types");
    }

    #[test]
    fn an_unrecognized_log_is_not_understood() {
        // Диагностика rustc без cargo-обёртки reason: ни JSON с reason, ни
        // заголовок error[…]/warning: — ничего не распознано.
        let text = r#"{"$message_type":"diagnostic","message":"mismatched types","level":"error"}"#;
        let digest = parse(text);
        assert!(!digest.understood);
        assert!(digest.suppressed > 0);
        // Напротив, строка cargo с reason распознана даже без ошибок.
        let cargo = parse("{\"reason\":\"build-finished\",\"success\":true}\n");
        assert!(cargo.understood);
    }
    #[test]
    fn the_summary_alone_ends_the_name_list_of_a_run() {
        // Второй прогон без заголовка «running N tests»: единственное, что
        // отделяет его блоки от списка имён первого, — сброс на «test result:».
        let text = "test t1 ... FAILED\n\nfailures:\n\n---- t1 stdout ----\n\
                    thread 't1' (1) panicked at a.rs:1:1:\nboom\n\nfailures:\n    t1\n\n\
                    test result: FAILED. 0 passed; 1 failed; 0 ignored;\n\n\
                    test t2 ... FAILED\n\nfailures:\n\n---- t2 stdout ----\n\
                    thread 't2' (2) panicked at b.rs:2:2:\nbang\n\nfailures:\n    t2\n\n\
                    test result: FAILED. 0 passed; 1 failed; 0 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.failed.len(), 2);
        assert_eq!(digest.failed[1].place, "b.rs:2:2");
    }

    #[test]
    fn suppressed_counts_every_folded_line_of_a_doctest_block() {
        // Непустые строки журнала: 11. Показаны или названы: заголовок прогона,
        // «test … FAILED», «failures:» ×2, заголовок блока, место паники, суть и
        // «test result:» — 8. Свёрнуты три: преамбула «Test executable failed»,
        // заметка о бэктрейсе и имя в сводном списке.
        let text = "running 1 test\ntest src/lib.rs - add (line 3) ... FAILED\n\
                    \nfailures:\n\n---- src/lib.rs - add (line 3) stdout ----\n\
                    Test executable failed (exit status: 101).\n\
                    \nthread 'main' panicked at src/lib.rs:5:1:\n\
                    assertion `left == right` failed\n\
                    \nnote: run with `RUST_BACKTRACE=1`\n\nfailures:\n    src/lib.rs - add (line 3)\n\n\
                    test result: FAILED. 0 passed; 1 failed; 0 ignored;\n";
        let digest = parse(text);
        assert_eq!(digest.suppressed, 3);
    }
}
