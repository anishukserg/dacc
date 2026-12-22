//! Один проход по строкам журнала: состояние разбора и по методу на каждую
//! форму строки. Метод возвращает `true`, когда строку разобрал, — остальные
//! формы для неё не проверяются; порядок проверок в [`Scan::line`] — порядок
//! разбора.

use super::super::digest_json::{is_cargo_shaped, split_line};
use super::super::digest_list;
use super::super::digest_nextest::Nextest;
use super::super::digest_run::{Block, Tests};
use super::super::digest_text::{
    cargo_status, crash_detail, crash_follows, head_of, run_closer, run_header, short_head,
    span_of, squeeze, test_line, Span,
};
use super::{Digest, Fail, Msg};

/// Заголовок ошибки/предупреждения без спана: спан идёт следующей строкой.
type Pending = (bool, Option<String>, String);

/// Состояние одного прогона по журналу.
#[derive(Default)]
pub(super) struct Scan {
    pub(super) digest: Digest,
    pub(super) tests: Tests,
    pending: Option<Pending>,
    block: Option<Block>,
    /// Вывод `cargo nextest run`: его строки и вывод тестов в них читает он сам.
    nextest: Nextest,
    /// Хоть один блок stdout упавшего уже закрыт: только после блоков второе
    /// «failures:» открывает сводный список имён, который избыточен — блоки
    /// уже назвали каждого — и сворачивается. Флаг живёт в пределах одного
    /// прогона libtest: сводка его сбрасывает, иначе блоки следующего бинарника
    /// принимались бы за список имён.
    blocks_seen: bool,
    /// Глубина открытых прогонов libtest: заголовок «running N tests» её
    /// увеличивает, сводка «test result:» уменьшает. Прогон глубже первого —
    /// вывод дочернего cargo, который тест запустил с унаследованным stdio: он
    /// чужой, его строки и счёт родителю не принадлежат. Глубина в конце журнала
    /// — число оборванных прогонов: бинарник упал, убит или журнал обрезан.
    depth: usize,
    /// Прогоны, оборванные на глазах: после «Caused by: process didn't exit
    /// successfully» глубина обнуляется, и следующие прогоны читаются как свои.
    cut: usize,
    /// Пока прогон открыт, заголовки «error…»/«warning…» — вывод теста.
    hide: bool,
    /// Состояние списка имён после «failures:».
    names: NameList,
    /// Счёт на входе в хвост строки cargo: к нему возвращается откат (см. `cargo_message`).
    mark: Option<(usize, usize)>,
    /// Заголовок в `pending` оставлен хвостом строки cargo, а не отдельной строкой журнала.
    pending_tail: bool,
}

/// Список имён после «failures:»: `listing` — следующие строки читаются как
/// имена, `naming` — список избыточен (блоки уже назвали упавших) и
/// сворачивается.
#[derive(Default)]
struct NameList {
    naming: bool,
    listing: bool,
}

impl Scan {
    /// Разбирает строку `line`; `at` — номер следующей строки (после этой),
    /// `lines` — весь журнал. Строка, которую судить заново, возвращается
    /// уменьшением `at`.
    pub(super) fn line(&mut self, line: &str, lines: &[&str], at: &mut usize, name: &str) {
        // Блок stdout упавшего теста читается до своей границы.
        if self.in_block(line, at) {
            return;
        }
        // Прогон nextest не внутри прогона libtest: от своего заголовка до итога.
        if self.depth == 0 && self.nextest.take(line, &mut self.digest) {
            return;
        }
        if self.in_nested_run(line, &lines[*at..]) {
            return;
        }
        if self.cargo_message(line, lines, at, name) {
            return;
        }
        let trimmed = line.trim();
        if self.heading(trimmed, &lines[*at..]) {
            return;
        }
        if self.span_after_heading(trimmed, at) {
            return;
        }
        if span_of(trimmed).is_some() {
            // Спан без заголовка перед ним: производная строка.
            self.digest.understood = true;
            self.digest.suppressed += 1;
            return;
        }
        if self.name_list(line, trimmed) {
            return;
        }
        self.run_structure(trimmed);
    }

    /// Строка внутри блока `---- имя stdout ----`; граница блока закрывает его
    /// и судится основным циклом, а не съедается.
    fn in_block(&mut self, line: &str, at: &mut usize) -> bool {
        let Some(mut open) = self.block.take() else {
            return false;
        };
        if Block::boundary(line) {
            self.digest.suppressed += open.rest;
            if let Some(fail) = open.finish() {
                self.tests.enrich(fail);
            }
            self.blocks_seen = true;
            // Строка границы судится основным циклом, а не съедается.
            *at -= 1;
        } else {
            open.feed(line);
            self.block = Some(open);
        }
        true
    }

    /// Вложенный прогон: всё, кроме его заголовка и сводки, — чужой вывод.
    fn in_nested_run(&mut self, line: &str, rest: &[&str]) -> bool {
        if self.depth <= 1 || run_header(line.trim()) || line.trim().starts_with("test result:") {
            return false;
        }
        // Вложенный прогон умер по сигналу: сводки он не напечатает, и
        // глубина не должна застрять на его счёт — родитель жив.
        if head_of(line.trim()).is_some_and(|(_, _, head)| run_closer(&head)) && crash_follows(rest)
        {
            self.depth -= 1;
        }
        self.digest.suppressed += usize::from(!line.trim().is_empty());
        true
    }

    /// Сообщение cargo: строка-объект JSON с полем reason. Текст за значением (stderr, лёгший
    /// между строкой и её переводом строки) судится отдельной строкой: теми же проверками.
    fn cargo_message(&mut self, line: &str, lines: &[&str], at: &mut usize, name: &str) -> bool {
        if !line.starts_with('{') {
            return false;
        }
        let split = split_line(line);
        for value in &split.messages {
            self.digest.cargo_line(value);
        }
        // Строка в форме сообщения cargo, которую читатель отверг, не
        // выпадает молча — вне прогона libtest; внутри него строка с
        // таким началом — вывод теста (`--nocapture`), то есть текст.
        if let Some(refusal) = split.refusal {
            if !self.hide && is_cargo_shaped(split.rest) {
                self.digest.unreadable_line(name, *at, refusal);
                return true;
            }
        }
        if split.rest.is_empty() {
            return !split.messages.is_empty();
        }
        if split.messages.is_empty() {
            return false;
        }
        // Строка журнала одна, и её уже посчитало сообщение: хвост свою пропущенную строку не
        // добавляет (иначе «suppressed 5 of 5 lines» при пяти строках и одной названной ошибке).
        // Номер строки у хвоста свой: его просьба «судить заново» (заголовок без спана перед ним
        // свернулся) повторяет суд над самим хвостом, а не отдаёт общему циклу всю строку —
        // сообщение в ней учлось бы второй раз.
        self.mark = Some(self.counts());
        let before = self.pending.clone();
        let mut tail_at = *at;
        self.line(split.rest, lines, &mut tail_at, name);
        if tail_at < *at {
            tail_at = *at;
            self.line(split.rest, lines, &mut tail_at, name);
        }
        // Строка показана сообщением: счёт хвоста откатывается, а свёртка ждавшего заголовка
        // (`remark`) остаётся; производная из хвоста при корне в «suppressed» не идёт.
        let (suppressed, cascade) = self.mark.take().unwrap_or_default();
        self.digest.tail_cascade += self.counts().1 - cascade;
        self.digest.suppressed = suppressed;
        // Заголовок, который хвост оставил ждать спана, тоже часть этой строки.
        self.pending_tail = self.pending.is_some() && self.pending != before;
        true
    }

    /// Заголовок ошибки или предупреждения; прежний заголовок без спана
    /// сворачивается прежде, чем новый займёт его место. Короткая форма
    /// (`--message-format=short`) несёт спан в той же строке.
    fn heading(&mut self, trimmed: &str, rest: &[&str]) -> bool {
        let found = head_of(trimmed)
            .map(|(is_error, code, head)| (is_error, code, head, None))
            .or_else(|| short_head(trimmed).map(|(e, c, h, span)| (e, c, h, Some(span))));
        let Some((is_error, code, head, inline)) = found else {
            return false;
        };
        self.digest.understood = true;
        // Внутри прогона заголовок — вывод теста: `--nocapture`, `compile_fail`
        // doctest печатают ожидаемые «error[…]». «test failed, to rerun» с
        // хвостом «Caused by: process didn't exit successfully» — слово
        // cargo о бинарнике, который не вышел как libtest: прогон оборван,
        // дальше идут следующие. Тот же итог без хвоста — вывод дочернего
        // cargo, чей тест просто упал. Строка сама второй ошибкой не
        // считается: провал несёт оборванный прогон.
        if self.hide {
            if run_closer(&head) && crash_follows(rest) {
                self.cut += 1;
                self.depth = 0;
                self.hide = false;
            }
            self.digest.suppressed += 1;
            return true;
        }
        self.fold_pending();
        // Бинарник вне прогона libtest (цель с `harness = false`, падение
        // при выходе) умер: «Caused by: process didn't exit successfully» —
        // его собственный корень, а не каскад чужого. Обычный провал тестов
        // (код 101) такого хвоста не имеет.
        if code.is_none() && run_closer(&head) {
            if let Some(exit) = crash_detail(rest) {
                let msg = Msg::bare(None, squeeze(&exit), 1);
                Digest::merge(&mut self.digest.crashes, msg);
                self.digest.suppressed += 1;
                return true;
            }
        }
        // Отказ nextest составить список тестов: бинарь называет строка под
        // заголовком, и без неё заголовок один на все бинарники.
        let head = digest_list::with_cause(&head, rest).unwrap_or(head);
        if let Some(span) = inline {
            self.digest.fold(is_error, code, span, &head);
        } else {
            self.pending = Some((is_error, code, head));
        }
        true
    }

    /// Прежний заголовок без спана сворачивается без места.
    fn fold_pending(&mut self) {
        if let Some(entry) = self.pending.take() {
            self.fold_entry(entry, Span::default());
        }
    }

    /// Сворачивает заголовок, ждавший спана. Заголовок из хвоста строки cargo уже показан её
    /// сообщением: его счёт «suppressed» и производная ошибка не прибавляют строку к пропущенным.
    fn fold_entry(&mut self, (is_error, code, head): Pending, span: Span) {
        let (suppressed, cascade) = self.counts();
        self.digest.fold(is_error, code, span, &head);
        if std::mem::take(&mut self.pending_tail) {
            self.digest.suppressed = suppressed;
            self.digest.tail_cascade += self.digest.cascade_count() - cascade;
        }
        self.remark();
    }

    /// Счёт строк, не показанных ничем: «suppressed» и число производных ошибок.
    fn counts(&self) -> (usize, usize) {
        (self.digest.suppressed, self.digest.cascade_count())
    }

    /// Свёртка заголовка, ждавшего перед хвостом строки, — не хвоста: откат счёта её не трогает.
    fn remark(&mut self) {
        if self.mark.is_some() {
            self.mark = Some(self.counts());
        }
    }

    /// Строка после заголовка без спана: спан, если это он, иначе заголовок
    /// сворачивается без места, а строка судится на следующей итерации.
    fn span_after_heading(&mut self, trimmed: &str, at: &mut usize) -> bool {
        let Some(entry) = self.pending.take() else {
            return false;
        };
        if let Some(span) = span_of(trimmed) {
            self.fold_entry(entry, span);
        } else {
            self.fold_entry(entry, Span::default());
            // Текущая строка — не спан; она судится на следующей итерации.
            *at -= 1;
        }
        true
    }

    /// «failures:» и список имён после него.
    fn name_list(&mut self, line: &str, trimmed: &str) -> bool {
        if line.trim_end() == "failures:" {
            self.digest.understood = true;
            self.names.naming = self.blocks_seen;
            self.names.listing = true;
            return true;
        }
        // Список имён после «failures:» — перечень упавших, который назвал их
        // сам libtest; он единственный источник имён, когда блоков нет.
        if self.names.listing {
            // Имя в списке libtest — строка с отступом в четыре пробела.
            if line.starts_with("    ") && !trimmed.is_empty() {
                self.tests.list(trimmed);
                self.digest.suppressed += 1;
                return true;
            }
            self.names.listing = false;
        }
        if self.names.naming {
            if trimmed.starts_with("test result:") {
                // Сводка закрывает список имён и судится ниже, а не съедается.
                self.names.naming = false;
            } else {
                if !trimmed.is_empty() {
                    self.digest.suppressed += 1;
                }
                return true;
            }
        }
        false
    }

    /// Структура прогона libtest: начало блока, сводка, заголовок прогона,
    /// строка теста, прочий текст.
    fn run_structure(&mut self, trimmed: &str) {
        if let Some(name) = trimmed
            .strip_prefix("---- ")
            .and_then(|rest| rest.strip_suffix(" stdout ----"))
        {
            self.digest.understood = true;
            self.block = Some(Block::new(name));
            return;
        }
        if trimmed.starts_with("test result:") {
            self.summary(trimmed);
            return;
        }
        if run_header(trimmed) {
            self.digest.understood = true;
            if self.depth == 0 {
                self.tests.begin();
                self.hide = true;
            } else {
                self.digest.suppressed += 1;
            }
            self.depth += 1;
            return;
        }
        if let Some((name, state)) = test_line(trimmed) {
            self.digest.understood = true;
            match state {
                "ok" => self.tests.passed_by_line += 1,
                "FAILED" => self.tests.failed.push(Fail {
                    name,
                    place: String::new(),
                    detail: String::new(),
                }),
                _ => self.tests.ignored_by_line += 1,
            }
            return;
        }
        if !trimmed.is_empty() {
            // Статус cargo — понятая структура: чистая сборка не несёт ни
            // ошибок, ни тестов, и без этого читалась бы как нераспознанная.
            self.digest.understood |= cargo_status(trimmed);
            self.digest.suppressed += 1;
        }
    }

    /// Сводка «test result:».
    fn summary(&mut self, trimmed: &str) {
        self.digest.understood = true;
        if self.depth > 1 {
            // Сводка вложенного прогона: счёт родителю не прибавляется.
            self.depth -= 1;
            self.digest.suppressed += 1;
            return;
        }
        self.depth = 0;
        self.hide = false;
        self.blocks_seen = false;
        self.tests.result(trimmed);
    }

    /// Конец журнала: открытый блок и заголовок без спана сворачиваются, итоги
    /// тестов и nextest уходят в digest.
    pub(super) fn finish(mut self) -> Digest {
        if let Some(open) = self.block.take() {
            self.digest.suppressed += open.rest;
            if let Some(fail) = open.finish() {
                self.tests.enrich(fail);
            }
        }
        self.fold_pending();
        let mut digest = self.digest;
        self.tests.into_digest(&mut digest);
        self.nextest.into_digest(&mut digest);
        digest.unfinished = self.depth;
        digest.cut = self.cut;
        digest
    }
}
