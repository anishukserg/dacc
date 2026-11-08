//! Общая часть тестов слияния и ослабления храповика (работа w-merge-loosening): коммит хуком,
//! расходящиеся ветви, слияние мимо хука, как его видит `msg-check --range`, и отказ
//! `loosening-unstated`. Файлы тестов подключают её через `#[path]` поверх `support/loosening.rs`.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code)]

use crate::common::{Run, TempRepo};

/// Трейлер причины ослабления.
pub const REASON: &str = "Dacc-Loosen: осознанное решение";

pub fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

pub fn branch(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned()
}

/// Коммит всего дерева хуком (пустой тоже); `extra` — строки трейлеров после `Dacc-Work`.
pub fn commit(repo: &TempRepo, subject: &str, extra: &str) {
    repo.git(&["add", "-A"]);
    let trailers = format!("Dacc-Work: w-dec\n{extra}");
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        subject,
        "-m",
        &trailers,
    ]);
}

/// Ветвь `side` и основная расходятся (файлы `side.txt` и `main.txt`); слияние стороны не закончено.
pub fn unfinished_merge(repo: &TempRepo) {
    let main = branch(repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("side.txt", "сторона\n");
    commit(repo, "[CHORE](cli): сторона", "");
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(repo, "[CHORE](cli): основная", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
}

/// Коммит слияния мимо хука: так его видит `msg-check --range` в чистом клоне.
pub fn conclude(repo: &TempRepo, trailer: &str) {
    repo.git(&["add", "-A"]);
    let trailers = format!("Dacc-Work: w-dec\n{trailer}");
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        &trailers,
    ]);
}

pub fn range(repo: &TempRepo, start: &str) -> Run {
    repo.tool(&["msg-check", "--range", &format!("{start}..HEAD")])
}

/// Отказ диапазонной проверки `loosening-unstated`, который называет ручку `knob`.
pub fn assert_unstated(run: &Run, knob: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "нет ручки «{knob}»: {out}");
}

/// Дописывает к последнему коммиту трейлер причины.
pub fn state_reason(repo: &TempRepo) {
    repo.git(&[
        "commit",
        "--amend",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        &format!("Dacc-Work: w-dec\n{REASON}"),
    ]);
}
