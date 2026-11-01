//! Сторона libtest разбора журнала (решение 71): сводный счёт тестов и блоки
//! «---- имя stdout ----» упавших. Разбор строк и свёртка сообщений — в
//! `digest_parse`, строковые формы — в `digest_text`.

use super::digest_parse::{Digest, Fail};
use super::digest_text::{count_after, panic_place, squeeze};

/// Имя упавшего теста, которого журнал не назвал: сводка насчитала провал, а
/// ни строка «test … FAILED», ни блок stdout его не показали (`--nocapture`).
pub(super) const UNNAMED: &str = "(not named in the log)";

/// Сводный счёт тестов: строки libtest, упавшие и их блоки.
#[derive(Default)]
pub(super) struct Tests {
    /// Счёт по строкам «test … ok/ignored», пока сводки не видели.
    pub(super) passed_by_line: usize,
    pub(super) ignored_by_line: usize,
    /// Сводные строки «test result:» виделись: их счёт авторитетнее.
    summary_seen: bool,
    summary: (usize, usize),
    /// Сколько упавших было названо до начала текущего прогона.
    base: usize,
    /// Имена из списка «failures:» текущего прогона — упавшие, как их назвал
    /// сам libtest.
    listed: Vec<String>,
    pub(super) failed: Vec<Fail>,
}

impl Tests {
    /// Блок stdout дополняет упавший тест местом и сутью паники.
    pub(super) fn enrich(&mut self, fail: Fail) {
        if let Some(known) = self.failed.iter_mut().find(|known| known.name == fail.name) {
            if known.place.is_empty() {
                known.place = fail.place;
                known.detail = fail.detail;
            }
        } else {
            self.failed.push(fail);
        }
    }

    /// Имя из списка «failures:».
    pub(super) fn list(&mut self, name: &str) {
        self.listed.push(name.to_owned());
    }

    /// Начало прогона: названное и перечисленное прежними прогонами ему не
    /// принадлежит.
    pub(super) fn begin(&mut self) {
        self.base = self.failed.len();
        self.listed.clear();
    }

    /// `test result: FAILED. 1 passed; 1 failed; 0 ignored; …` — счёт целиком
    /// и провалы этого прогона: сводка насчитала больше упавших, чем журнал
    /// назвал (`--nocapture`: ни строки FAILED, ни блока). Недостающих называет
    /// список «failures:» этого же прогона — но не больше, чем насчитала сводка:
    /// отчёт, напечатанный тестом с такой же строкой, провалов не плодит. Кого
    /// не назвал никто, тот безымянный, но не потерянный.
    pub(super) fn result(&mut self, line: &str) {
        self.summary_seen = true;
        self.summary.0 += count_after(line, " passed;");
        self.summary.1 += count_after(line, " ignored;");
        let named = self.failed.len().saturating_sub(self.base);
        let mut missing = count_after(line, " failed;").saturating_sub(named);
        for name in std::mem::take(&mut self.listed) {
            if missing > 0 && !self.failed.iter().any(|known| known.name == name) {
                missing -= 1;
                self.failed.push(Fail {
                    name,
                    place: String::new(),
                    detail: String::new(),
                });
            }
        }
        for _ in 0..missing {
            self.failed.push(Fail {
                name: UNNAMED.to_owned(),
                place: String::new(),
                detail: "the test result: summary counts it failed".to_owned(),
            });
        }
        self.base = self.failed.len();
    }

    pub(super) fn into_digest(self, digest: &mut Digest) {
        let (passed, ignored) = if self.summary_seen {
            self.summary
        } else {
            (self.passed_by_line, self.ignored_by_line)
        };
        digest.passed = passed;
        digest.ignored = ignored;
        digest.failed = self.failed;
    }
}

/// Блок «---- имя stdout ----»: копит место и первые строки паники, хвост
/// считает свёрнутым.
pub(super) struct Block {
    name: String,
    place: String,
    detail: Vec<String>,
    pub(super) rest: usize,
    /// Вторая паника увиделась: причина названа первой, остальное — следствие.
    sealed: bool,
}

impl Block {
    pub(super) fn new(name: &str) -> Block {
        Block {
            name: name.to_owned(),
            place: String::new(),
            detail: Vec::new(),
            rest: 0,
            sealed: false,
        }
    }

    /// Строка границы: следующий заголовок блока, сводка или «failures:».
    pub(super) fn boundary(&self, line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.starts_with("---- ")
            || trimmed.starts_with("test result:")
            || trimmed == "failures:"
    }

    /// Питает блок строкой; блок закрывается только границей или концом файла.
    pub(super) fn feed(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            // Пустая строка внутри блока не рвёт его: преамбула harness doctest
            // несёт пустые строки перед строкой паники. Как и вне блока, пустая
            // строка не считается свёрнутой.
            return;
        }
        if let Some(place) = panic_place(trimmed) {
            if self.place.is_empty() {
                // Первое место паники сбрасывает преамбулу, накопленную до неё;
                // сброшенные строки свёрнуты и считаются.
                self.place = place;
                self.rest += self.detail.len();
                self.detail.clear();
            } else {
                // Вторая паника — следствие первой (`join().unwrap()` после
                // паники потока): причина остаётся названной первой.
                self.sealed = true;
                self.rest += 1;
            }
            return;
        }
        // Шаблонная заметка libtest о бэктрейсе и всё после второй паники —
        // производные строки.
        if self.sealed || trimmed.starts_with("note: run with `RUST_BACKTRACE") {
            self.rest += 1;
            return;
        }
        if self.detail.len() < 3 {
            self.detail.push(squeeze(trimmed));
        } else {
            self.rest += 1;
        }
    }

    pub(super) fn finish(self) -> Option<Fail> {
        (!self.place.is_empty() || !self.detail.is_empty()).then_some(Fail {
            name: self.name,
            place: self.place,
            detail: self.detail.join(" "),
        })
    }
}
